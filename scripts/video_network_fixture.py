"""有界 TCP 弱网夹具：带宽、单向延迟、恢复；不模拟 UDP 丢包，不读取载荷。"""
import argparse
import json
import math
from pathlib import Path
import queue
import socket
import threading
import time

CHUNK = 4096
DEFAULT_QUEUE_BYTES = 1 << 20
PACING_BURST_BYTES = 4 * CHUNK


def validate(phases):
    if not isinstance(phases, list) or not phases:
        raise ValueError('phases must be a nonempty list')
    for phase in phases:
        if not isinstance(phase, dict) or set(phase) != {'seconds', 'mbps', 'delay_ms'}:
            raise ValueError('TCP phases require seconds, mbps and delay_ms; packet loss is unsupported')
        for key, value in phase.items():
            if isinstance(value, bool) or not isinstance(value, (int, float)) or not math.isfinite(value):
                raise ValueError('phase numbers must be finite')
            if value < 0 or (key == 'seconds' and value == 0):
                raise ValueError('invalid phase duration/rate/delay')
    return phases


class Fixture:
    def __init__(self, upstream, phases, listen=('127.0.0.1', 0), max_connections=16, queue_bytes=DEFAULT_QUEUE_BYTES):
        self.upstream, self.phases = upstream, validate(phases)
        self.max_connections = max_connections
        if not 1 <= max_connections <= 64 or not 65536 <= queue_bytes <= 4 << 20:
            raise ValueError('invalid connection or queue budget')
        self.queue_chunks = math.ceil(queue_bytes / CHUNK)
        self.stop = threading.Event()
        self.lock = threading.Lock()
        self.started = None
        self.started_wall_ms = None
        self.connections = set()
        self.threads = []
        self.transferred = {'up': 0, 'down': 0}
        self.peak_queued = 0
        self.errors = []
        self.listener = socket.socket()
        self.listener.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
        self.listener.bind(listen)
        self.listener.listen(max_connections)
        self.listener.settimeout(.2)
        self.address = self.listener.getsockname()

    def phase(self, now=None):
        elapsed = 0 if self.started is None else (time.monotonic() if now is None else now) - self.started
        for phase in self.phases:
            if elapsed < phase['seconds']: return phase
            elapsed -= phase['seconds']
        return self.phases[-1]

    def spawn(self, fn, *args):
        thread = threading.Thread(target=fn, args=args, daemon=True)
        self.threads.append(thread)
        thread.start()

    def start(self):
        self.spawn(self.accept)
        return self

    def accept(self):
        while not self.stop.is_set():
            try: client, _ = self.listener.accept()
            except socket.timeout: continue
            except OSError: return
            with self.lock:
                full = len(self.connections) >= self.max_connections
            if full:
                client.close()
                continue
            try: server = socket.create_connection(self.upstream, timeout=3)
            except OSError as error:
                client.close()
                with self.lock: self.errors.append(type(error).__name__)
                continue
            for conn in (client, server):
                conn.settimeout(None)
                conn.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
                conn.setsockopt(socket.SOL_SOCKET, socket.SO_SNDBUF, 16384)
                conn.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, 16384)
            with self.lock:
                if self.stop.is_set():
                    client.close()
                    server.close()
                    return
                if self.started is None:
                    self.started = time.monotonic()
                    self.started_wall_ms = time.time_ns() // 1_000_000
                pair = (client, server)
                self.connections.add(pair)
            self.spawn(self.connection, pair)

    def connection(self, pair):
        closed = threading.Event()

        def wait_until(deadline):
            # Windows 的 Event.wait 会受粗定时粒度影响。使用 Python 高分辨率
            # sleep，并按绝对时间偿还迟醒；退出最多额外等待 20 ms。
            while not self.stop.is_set() and not closed.is_set():
                remaining = deadline - time.monotonic()
                if remaining <= 0: return False
                time.sleep(min(remaining, .02))
            return True

        def direction(source, dest, name):
            chunks = queue.Queue(self.queue_chunks)

            def read():
                try:
                    while not self.stop.is_set() and not closed.is_set():
                        data = source.recv(CHUNK)
                        item = (time.monotonic(), data)
                        while not self.stop.is_set() and not closed.is_set():
                            try:
                                chunks.put(item, timeout=.1)
                                with self.lock: self.peak_queued = max(self.peak_queued, chunks.qsize() * CHUNK)
                                break
                            except queue.Full: pass
                        if not data: break
                except OSError:
                    closed.set()

            reader = threading.Thread(target=read, daemon=True)
            reader.start()
            deadline = 0
            try:
                while not self.stop.is_set() and not closed.is_set():
                    try: received, data = chunks.get(timeout=.1)
                    except queue.Empty: continue
                    if not data:
                        dest.shutdown(socket.SHUT_WR)
                        break
                    phase = self.phase()
                    # 限速仅用于下行；延迟分别作用于两个方向，配置值为单向延迟。
                    rate = phase['mbps'] * 1_000_000 / 8 if name == 'down' else 0
                    deadline = max(received + phase['delay_ms'] / 1000, deadline)
                    if wait_until(deadline): break
                    dest.sendall(data)
                    deadline = (max(deadline, time.monotonic() - PACING_BURST_BYTES / rate) + len(data) / rate
                                if rate else time.monotonic())
                    with self.lock: self.transferred[name] += len(data)
            except OSError:
                if not self.stop.is_set(): closed.set()
            finally:
                if closed.is_set() or self.stop.is_set():
                    for conn in pair:
                        try: conn.shutdown(socket.SHUT_RDWR)
                        except OSError: pass
                reader.join(timeout=2)

        up = threading.Thread(target=direction, args=(*pair, 'up'), daemon=True)
        up.start()
        direction(pair[1], pair[0], 'down')
        up.join()
        for conn in pair: conn.close()
        with self.lock: self.connections.discard(pair)

    def report(self):
        with self.lock:
            return {'v': 1, 'transport': 'tcp', 'packetLossSupported': False,
                    'pacingVersion': 2, 'maxPacingBurstBytes': PACING_BURST_BYTES,
                    'startedAtMs': self.started_wall_ms,
                    'elapsedSeconds': None if self.started is None else time.monotonic() - self.started,
                    'activeConnections': len(self.connections), 'transferredBytes': dict(self.transferred),
                    'peakQueuedBytesPerDirection': self.peak_queued,
                    'queueLimitBytesPerDirection': (self.queue_chunks + 2) * CHUNK,
                    'phases': self.phases, 'errors': list(self.errors)}

    def close(self):
        self.stop.set()
        self.listener.close()
        with self.lock: pairs = list(self.connections)
        for pair in pairs:
            for conn in pair:
                try: conn.shutdown(socket.SHUT_RDWR)
                except OSError: pass
        for thread in self.threads: thread.join(timeout=5)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--upstream-host', default='127.0.0.1')
    parser.add_argument('--upstream-port', type=int, required=True)
    parser.add_argument('--listen-port', type=int, required=True)
    parser.add_argument('--phases', type=Path, required=True)
    parser.add_argument('--report', type=Path, required=True)
    args = parser.parse_args()
    fixture = Fixture((args.upstream_host, args.upstream_port), json.loads(args.phases.read_text(encoding='utf-8')),
                      listen=('127.0.0.1', args.listen_port)).start()
    print(json.dumps({'listen': fixture.address, 'phasesStart': 'first accepted connection'}), flush=True)
    try:
        while fixture.started is None or time.monotonic() - fixture.started < sum(p['seconds'] for p in fixture.phases):
            if fixture.stop.wait(.2): break
    except KeyboardInterrupt: pass
    finally:
        fixture.close()
        args.report.parent.mkdir(parents=True, exist_ok=True)
        args.report.write_text(json.dumps(fixture.report(), indent=2), encoding='utf-8')


if __name__ == '__main__': main()
