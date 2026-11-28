"""校准夹具的饱和吞吐，保存实际速率和工具摘要；不涉及已安装服务。"""
import argparse
import hashlib
import json
from pathlib import Path
import socket
import threading
import time
from video_network_fixture import Fixture


def calibrate():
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
        with socket.create_connection(fixture.address, timeout=15) as client:
            started = time.monotonic()
            received = bytearray()
            while data := client.recv(65536): received.extend(data)
            elapsed = time.monotonic() - started
        rate = len(received) * 8 / elapsed / 1_000_000
        return {'v': 1, 'pacingVersion': fixture.report()['pacingVersion'], 'bytes': len(received),
                'seconds': elapsed, 'targetMbps': 5, 'actualMbps': rate, 'errors': errors,
                'fixtureSha256': hashlib.sha256(Path(__file__).with_name('video_network_fixture.py').read_bytes()).hexdigest(),
                'passed': received == payload and not errors and 4.5 <= rate <= 5.5}
    finally:
        fixture.close()
        worker.join(timeout=3)
        server.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    result = calibrate()
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2), encoding='utf-8')
    print(json.dumps(result))
    if not result['passed']: raise SystemExit(1)


if __name__ == '__main__': main()
