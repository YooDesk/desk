"""Compare a declared synthetic reconstruction quality point; no desktop capture."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import subprocess


TEST = 'video_codec::tests::synthetic_av1_reference_updates_and_single_frame_omission'
PLAN = [('baseline-q2-before', '2', False), ('baseline-q1p90', '1.90', False),
        ('baseline-q1p95', '1.95', False), ('baseline-q1p975', '1.975', False),
        ('shared-q2', '2', True), ('baseline-q2-after', '2', False)]


def read_text(path):
    raw = Path(path).read_bytes()
    return raw.decode('utf-16' if raw.startswith((b'\xff\xfe', b'\xfe\xff')) else 'utf-8-sig')


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def objective(row):
    metrics = row['metrics']
    errors, samples = metrics['sourceSquaredError'], metrics['sourceSamples']
    if (len(errors) != 3 or len(samples) != 3 or
            any(type(v) is not int or v < 0 for v in errors) or
            any(type(v) is not int or v <= 0 for v in samples) or sum(errors) == 0):
        raise ValueError('invalid synthetic reconstruction measurements')
    return 10 * math.log10(65025 * sum(samples) / sum(errors))


def compare(row, target, tolerance=0.05):
    metrics, reference = row['metrics'], target['metrics']
    equal = (all(row[k] == target[k] for k in ('width', 'height')) and
             all(metrics[k] == reference[k] for k in
                 ('actualEncoderThreads', 'warmupFrames', 'measuredFrames', 'sourceSamples')))
    delta = objective(row) - objective(target)
    matched = equal and abs(delta) <= tolerance
    return {'report': row['report'], 'comparableConditions': equal,
            'objectiveDeltaDb': delta, 'objectiveMatched': matched,
            'sharedToBaselineBytesRatio': reference['encodedBytes'] / metrics['encodedBytes'] if matched else None,
            'sharedToBaselineEncodeMeanRatio': reference['encodeMeanMs'] / metrics['encodeMeanMs'] if matched else None}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--build-log', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--frames', type=int, choices=(40, 600), default=40)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    if args.output.exists():
        raise ValueError('preserve prior diagnostic evidence')
    artifacts = []
    finished = False
    for line in read_text(args.build_log).splitlines():
        try:
            event = json.loads(line)
        except json.JSONDecodeError:
            continue
        if event.get('reason') == 'build-finished':
            finished = event.get('success') is True
        if (event.get('reason') == 'compiler-artifact' and event.get('executable') and
                event.get('target', {}).get('name') == 'desk_engine' and
                event.get('profile', {}).get('test')):
            artifacts.append(Path(event['executable']))
    if not finished or len(artifacts) != 1:
        raise ValueError('one successful Cargo SDK test artifact required')
    binary = artifacts[0]
    args.output.mkdir(parents=True)
    base = {key: value for key, value in os.environ.items()
            if not key.startswith('DESK_TEST_AV1_REFERENCE_')}
    base.update(DESK_TEST_AV1_REFERENCE_METRICS='1', DESK_TEST_AV1_REFERENCE_REQUEST_IDR='1',
                DESK_TEST_AV1_REFERENCE_SIZE='2560x1440', DESK_TEST_AV1_REFERENCE_METRIC_FRAMES=str(args.frames))
    contract = {'scope': f'{args.frames} synthetic unpaced frames, {args.frames - 8} measured; weighted420 PSNR proxy only; excludes subjective quality, paced throughput, desktop FPS and network acceptance',
                'objective': {'target': 'shared-q2', 'toleranceDb': 0.05},
                'plan': PLAN, 'binarySha256': digest(binary),
                'sourceSha256': digest(root / 'desk-engine/src/video_codec.rs'),
                'engineLockSha256': digest(root / 'desk-engine/Cargo.lock'),
                'aomSourceSha256': digest(root / 'artifacts/rustdesk-engine-src/libs/scrap/src/common/aom.rs'),
                'sharedEncoderSourceSha256': digest(root / 'artifacts/rustdesk-engine-src/src/server/video_service.rs'),
                'buildLogSha256': digest(args.build_log), 'runnerSha256': digest(__file__)}
    (args.output / 'plan.json').write_text(json.dumps(contract, indent=2) + '\n', encoding='utf-8')
    rows = []
    for label, quality, shared in PLAN:
        report = (args.output / (label + '.json')).resolve()
        env = dict(base, DESK_TEST_AV1_REFERENCE_QUALITY=quality,
                   DESK_TEST_AV1_REFERENCE_REPORT=str(report))
        if shared:
            env.update(DESK_TEST_AV1_REFERENCE_NONREFERENCE='1', DESK_TEST_AV1_REFERENCE_SHARED_SCHEDULE='1')
        with (args.output / (label + '.log')).open('xb') as output:
            result = subprocess.run([str(binary), '--exact', TEST, '--ignored', '--nocapture', '--test-threads=1'],
                                    cwd=root / 'desk-engine', env=env, stdout=output, stderr=subprocess.STDOUT,
                                    timeout=180, creationflags=subprocess.CREATE_NO_WINDOW if os.name == 'nt' else 0)
        print(json.dumps({'case': label, 'exitCode': result.returncode}), flush=True)
        if result.returncode:
            raise SystemExit(result.returncode)
        row = json.loads(read_text(report))
        if (row['width'] != 2560 or row['height'] != 1440 or
                not math.isclose(row['qualityRatio'], float(quality), rel_tol=0, abs_tol=1e-6) or
                row['explicitReferenceControlConfigured'] != shared or row['sharedReferenceSchedule'] != shared or
                row['metrics']['measuredFrames'] != args.frames - 8 or len(row['rows']) != args.frames):
            raise ValueError('synthetic diagnostic contract mismatch')
        expected_y = 2560 * 1440 * (args.frames - 8)
        if row['metrics']['sourceSamples'] != [expected_y, expected_y // 4, expected_y // 4]:
            raise ValueError('synthetic reconstruction sample coverage mismatch')
        row.update(report=report.name, sha256=digest(report), objectivePsnrDb=objective(row))
        rows.append(row)
    target = next(row for row in rows if row['report'] == 'shared-q2.json')
    comparisons = [compare(row, target) for row in rows if row is not target]
    summary = {**contract, 'results': [{key: value for key, value in row.items() if key != 'rows'} for row in rows],
               'comparisons': comparisons, 'objectiveMatches': sum(row['objectiveMatched'] for row in comparisons)}
    (args.output / 'summary.json').write_text(json.dumps(summary, indent=2) + '\n', encoding='utf-8')
    print(json.dumps({'completedRuns': len(rows), 'objectiveMatches': summary['objectiveMatches']}), flush=True)


if __name__ == '__main__':
    main()
