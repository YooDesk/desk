"""同场景单轮回归门槛；不把一次对照称为统计显著性证明。"""
import argparse
import json
from pathlib import Path
from video_network_report import summarize


def compare(baseline, candidate):
    profile = baseline['networkProfile']
    if candidate['networkProfile'] != profile:
        raise ValueError('network profiles differ')
    for key in ('requestedFps',):
        if baseline[key] != candidate[key]: raise ValueError('capture settings differ')
    for key in ('width', 'height'):
        if baseline['diagnostics']['firstFrameDiag'][key] != candidate['diagnostics']['firstFrameDiag'][key]:
            raise ValueError('decoded geometry differs')
    if baseline.get('networkFixture', {}).get('phases') != candidate.get('networkFixture', {}).get('phases'):
        raise ValueError('network timelines differ')
    if baseline.get('networkFixture', {}).get('pacingVersion', 1) != candidate.get('networkFixture', {}).get('pacingVersion', 1):
        raise ValueError('network pacing versions differ; rebaseline with the same calibrated fixture')
    for key in ('queueLimitBytesPerDirection', 'maxPacingBurstBytes'):
        if baseline.get('networkFixture', {}).get(key) != candidate.get('networkFixture', {}).get(key):
            raise ValueError('network queue or pacing budgets differ')
    initial_rate = lambda report: next((row['encoderTargetKbps'] for row in report['nativeVideoMetrics'] if row['encoderTargetKbps'] > 0), None)
    if initial_rate(baseline) is None or initial_rate(baseline) != initial_rate(candidate):
        raise ValueError('initial encoder targets differ')
    if baseline['diagnostics'].get('codecConfigured') != candidate['diagnostics'].get('codecConfigured'):
        raise ValueError('decoder codecs differ')
    a, b = summarize(baseline), summarize(candidate)
    checks = {'candidateOwnGate': candidate['networkPassed'],
              'sourceAnimation': candidate['sourceAnimationFps'] >= 142,
              'noDecodeErrors': not candidate['errors'] and not candidate['diagnostics'].get('decodeErrors')
                                and not candidate['diagnostics'].get('chunkErrors'),
              'sameNativeConnection': len({row['conn'] for row in candidate['nativeVideoMetrics']}) == 1,
              'noUnexpectedReconfigure': candidate.get('decoderReconfigurations', 0) == 0,
              'finalRate': candidate['finalDecodeFps'] >= 142,
              'outputGap': candidate['decodeGapPeakMs'] <= baseline['decodeGapPeakMs'] * 1.25 + 10}
    if profile == 'healthy':
        checks['healthyThroughput'] = candidate['measuredDecodeFps'] >= max(142, baseline['measuredDecodeFps'] - 2)
    else:
        old, new = a['phases'][1], b['phases'][1]
        checks['degradedThroughput'] = new['decodedFps'] is not None and old['decodedFps'] is not None and new['decodedFps'] >= old['decodedFps'] - 2
        checks['recovery'] = b['recoverySeconds'] is not None and a['recoverySeconds'] is not None and b['recoverySeconds'] <= a['recoverySeconds'] + 2
        if profile == 'bandwidth':
            checks['lessQueueing'] = (new['sourceAckP95PeakMs'] <= old['sourceAckP95PeakMs'] * .8 or
                                      new['inflightSamplePeakBytes'] <= old['inflightSamplePeakBytes'] * .8)
    return {'v': 1, 'profile': profile, 'baselineSha256': baseline['pluginSha256'],
            'candidateSha256': candidate['pluginSha256'], 'checks': checks,
            'passed': all(checks.values()), 'baseline': a, 'candidate': b}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('baseline', type=Path)
    parser.add_argument('candidate', type=Path)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    result = compare(json.loads(args.baseline.read_text(encoding='utf-8')), json.loads(args.candidate.read_text(encoding='utf-8')))
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2), encoding='utf-8')
    print(json.dumps({key: result[key] for key in ('profile', 'passed', 'checks')}))
    if not result['passed']: raise SystemExit(1)


if __name__ == '__main__': main()
