"""汇总真实桌面测试报告与原生指标；阶段均值和窗口 P95 分开标记。"""
import argparse
import json
from pathlib import Path


def summarize(report):
    if report['networkProfile'] not in ('healthy', 'bandwidth', 'latency'):
        raise ValueError('unknown versioned network profile')
    native = report['nativeVideoMetrics']
    samples = report['samples']
    if not native or len(samples) < 2:
        raise ValueError('native metrics and at least two browser samples are required')
    started = report.get('networkFixture', {}).get('startedAtMs')
    phases = [('whole', None, None)] if started is None else [
        ('before', started, started + 22000), ('degraded', started + 22000, started + 45000),
        ('recovered', started + 45000, None)]
    result = {'v': 1, 'profile': report['networkProfile'], 'pluginSha256': report['pluginSha256'],
              'sourceCommit': report['sourceCommit'], 'metricWindow': 'last up to 256 ACK/output intervals',
              'phases': [], 'errors': report.get('errors', [])}
    for name, begin, end in phases:
        in_phase = lambda t: (begin is None or t >= begin) and (end is None or t < end)
        rows = [s for s in native if in_phase(s['atMs'])]
        browser = [s for s in samples if in_phase(s.get('utcMs', 0))]
        fps = None
        if len(browser) >= 2:
            fps = (browser[-1]['decodedFrames'] - browser[0]['decodedFrames']) * 1000 / (browser[-1]['t'] - browser[0]['t'])
        result['phases'].append({'phase': name, 'nativeSamples': len(rows), 'browserSamples': len(browser),
            'decodedFps': fps,
            'inflightSamplePeakBytes': max((s['inflightBytes'] for s in rows), default=None),
            'sourceAckP95PeakMs': max((s['sourceAckP95Ms'] for s in rows), default=None),
            'ackGapPeakMs': max((s['ackGapMaxMs'] for s in rows), default=None),
            'minimumFpsTarget': min((s['fpsTarget'] for s in rows), default=None),
            'minimumEncoderTargetKbps': min((s['encoderTargetKbps'] for s in rows), default=None),
            'blockedSamples': sum(bool(s['blocked']) for s in rows)})
        result['phases'][-1].update({
            'minimumWindowBudgetBytes': min((s['windowBudgetBytes'] for s in rows if 'windowBudgetBytes' in s), default=None),
            'maximumFrameLimit': max((s['windowFrameLimit'] for s in rows if 'windowFrameLimit' in s), default=None),
            'maximumDecoderReserve': max((s['decoderReserveFrames'] for s in rows if 'decoderReserveFrames' in s), default=None),
        })
    # 以恢复后连续三个一秒样本 >= 目标容差为恢复点，不把单个突发输出当恢复。
    result['recoverySeconds'] = None
    if started is not None:
        after = [s for s in samples if s.get('utcMs', 0) >= started + 45000]
        for i in range(2, len(after)):
            rates = [(after[j]['decodedFrames'] - after[j-1]['decodedFrames']) * 1000 /
                     (after[j]['t'] - after[j-1]['t']) for j in range(max(1, i-2), i+1)]
            if len(rates) == 3 and min(rates) >= 142:
                result['recoverySeconds'] = (after[i]['utcMs'] - started - 45000) / 1000
                break
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('report', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    result = summarize(json.loads(args.report.read_text(encoding='utf-8')))
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2), encoding='utf-8')
    print(json.dumps(result, ensure_ascii=False))


if __name__ == '__main__': main()
