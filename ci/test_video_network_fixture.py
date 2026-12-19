"""真实回环字节流验证限速/延迟及关闭，不使用视频模拟器代替桌面验收。"""
from pathlib import Path
import socket
import sys
import threading
import time
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'scripts'))
from video_network_fixture import Fixture, validate


class NetworkFixtureTests(unittest.TestCase):
    def test_invalid_or_misrepresented_loss_scenarios_are_rejected(self):
        for phases in ([], [{'seconds': 1, 'mbps': 5, 'delay_ms': 0, 'loss_percent': 1}],
                       [{'seconds': 1, 'mbps': float('nan'), 'delay_ms': 0}]):
            with self.assertRaises(ValueError): validate(phases)

    def test_real_bytes_are_delayed_rate_limited_and_queue_is_bounded(self):
        server = socket.socket()
        server.bind(('127.0.0.1', 0))
        server.listen()
        payload = bytes(range(256)) * 64
        def serve():
            conn, _ = server.accept()
            with conn:
                self.assertEqual(conn.recv(4), b'test')
                conn.sendall(payload)
                conn.shutdown(socket.SHUT_WR)
        worker = threading.Thread(target=serve)
        worker.start()
        fixture = Fixture(server.getsockname(), [{'seconds': 5, 'mbps': .131072, 'delay_ms': 30}]).start()
        try:
            with socket.create_connection(fixture.address, timeout=5) as client:
                start = time.monotonic()
                client.sendall(b'test')
                client.shutdown(socket.SHUT_WR)
                received = bytearray()
                while data := client.recv(4096): received.extend(data)
                elapsed = time.monotonic() - start
            self.assertEqual(received, payload)
            self.assertGreaterEqual(elapsed, .75)
            self.assertLess(elapsed, 4)
            report = fixture.report()
            self.assertLessEqual(report['peakQueuedBytesPerDirection'], report['queueLimitBytesPerDirection'])
            self.assertEqual(report['transferredBytes'], {'up': 4, 'down': len(payload)})
        finally:
            fixture.close()
            worker.join(timeout=3)
            server.close()
        self.assertFalse(any(t.is_alive() for t in fixture.threads))

    def test_phases_recover_without_restarting_the_carrier(self):
        fixture = Fixture(('127.0.0.1', 1), [
            {'seconds': 1, 'mbps': 0, 'delay_ms': 0},
            {'seconds': 2, 'mbps': 5, 'delay_ms': 50},
            {'seconds': 1, 'mbps': 0, 'delay_ms': 0}])
        try:
            fixture.started = 10
            self.assertEqual(fixture.phase(10.5)['mbps'], 0)
            self.assertEqual(fixture.phase(11.5)['mbps'], 5)
            self.assertEqual(fixture.phase(13.5)['mbps'], 0)
        finally: fixture.close()

    def test_five_mbps_saturated_link_is_calibrated_not_only_upper_bounded(self):
        server = socket.socket()
        server.bind(('127.0.0.1', 0))
        server.listen()
        payload = bytes(range(256)) * 4096
        errors = []
        def serve():
            try:
                conn, _ = server.accept()
                with conn:
                    conn.sendall(payload)
                    conn.shutdown(socket.SHUT_WR)
            except OSError as error: errors.append(type(error).__name__)
        worker = threading.Thread(target=serve)
        worker.start()
        fixture = Fixture(server.getsockname(), [{'seconds': 20, 'mbps': 5, 'delay_ms': 0}]).start()
        try:
            with socket.create_connection(fixture.address, timeout=10) as client:
                received = bytearray()
                while len(received) < 65536:
                    chunk = client.recv(65536 - len(received))
                    self.assertTrue(chunk)
                    received.extend(chunk)
                warmup = len(received)
                started = time.monotonic()
                while data := client.recv(65536): received.extend(data)
                rate = (len(received) - warmup) * 8 / (time.monotonic() - started) / 1_000_000
            self.assertEqual(received, payload)
            self.assertGreaterEqual(rate, 4.5, 'coarse scheduler waits must not turn a 5-Mbps link into 2 Mbps')
            self.assertLessEqual(rate, 5.5)
            self.assertEqual(fixture.report()['pacingVersion'], 2)
        finally:
            fixture.close()
            worker.join(timeout=3)
            server.close()
        self.assertEqual(errors, [])
        self.assertFalse(worker.is_alive())


if __name__ == '__main__': unittest.main()
