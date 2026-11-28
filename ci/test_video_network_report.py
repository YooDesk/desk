from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'scripts'))
from video_network_report import summarize


class NetworkReportTests(unittest.TestCase):
    def report(self, rates):
        count = 0
        samples = []
        for i, rate in enumerate(rates):
            count += rate
            samples.append({'utcMs': 46000 + i * 1000, 't': i * 1000, 'decodedFrames': count})
        return {'networkProfile': 'bandwidth', 'networkFixture': {'startedAtMs': 0},
                'pluginSha256': 'fixture', 'sourceCommit': 'fixture', 'samples': samples,
                'nativeVideoMetrics': [{'atMs': 30000, 'inflightBytes': 100, 'sourceAckP95Ms': 200,
                    'ackGapMaxMs': 50, 'fpsTarget': 30, 'encoderTargetKbps': 5000, 'blocked': True}]}

    def test_single_decode_burst_does_not_count_as_recovery(self):
        result = summarize(self.report([0, 500, 0, 0, 0]))
        self.assertIsNone(result['recoverySeconds'])
        degraded = result['phases'][1]
        self.assertEqual(degraded['inflightSamplePeakBytes'], 100)
        self.assertEqual(degraded['blockedSamples'], 1)
        self.assertIsNone(degraded['decodedFps'])

    def test_three_full_intervals_are_required_for_recovery(self):
        result = summarize(self.report([0, 144, 144, 144, 144]))
        self.assertEqual(result['recoverySeconds'], 4)

    def test_empty_or_unversioned_reports_are_not_silently_accepted(self):
        report = self.report([0, 144])
        report['networkProfile'] = 'packet-loss'
        with self.assertRaises(ValueError): summarize(report)
        report['networkProfile'] = 'bandwidth'
        report['nativeVideoMetrics'] = []
        with self.assertRaises(ValueError): summarize(report)


if __name__ == '__main__': unittest.main()
