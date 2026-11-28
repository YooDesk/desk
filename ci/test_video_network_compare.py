from copy import deepcopy
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'scripts'))
from video_network_compare import compare


class NetworkComparisonTests(unittest.TestCase):
    def healthy(self):
        return {'networkProfile': 'healthy', 'requestedFps': 144, 'networkPassed': True,
            'sourceAnimationFps': 144, 'finalDecodeFps': 144, 'decodeGapPeakMs': 40,
            'measuredDecodeFps': 144, 'errors': [], 'pluginSha256': 'fixture', 'sourceCommit': 'fixture',
            'diagnostics': {'firstFrameDiag': {'width': 2560, 'height': 1440}},
            'samples': [{'t': 0, 'decodedFrames': 0}, {'t': 1000, 'decodedFrames': 144}],
            'nativeVideoMetrics': [{'atMs': 0, 'conn': 1, 'inflightBytes': 100, 'sourceAckP95Ms': 10,
                'ackGapMaxMs': 10, 'fpsTarget': 144, 'encoderTargetKbps': 40000, 'blocked': False}]}

    def test_own_gate_cannot_hide_a_measured_throughput_regression(self):
        baseline = self.healthy()
        self.assertTrue(compare(baseline, deepcopy(baseline))['passed'])
        candidate = deepcopy(baseline)
        candidate['measuredDecodeFps'] = 135
        result = compare(baseline, candidate)
        self.assertFalse(result['passed'])
        self.assertFalse(result['checks']['healthyThroughput'])

    def test_mismatched_geometry_or_network_scenarios_are_not_comparable(self):
        baseline = self.healthy()
        candidate = deepcopy(baseline)
        candidate['diagnostics']['firstFrameDiag']['width'] = 1280
        with self.assertRaises(ValueError): compare(baseline, candidate)
        candidate = deepcopy(baseline)
        candidate['networkProfile'] = 'latency'
        with self.assertRaises(ValueError): compare(baseline, candidate)
        candidate = deepcopy(baseline)
        candidate['networkFixture'] = {'pacingVersion': 2}
        with self.assertRaises(ValueError): compare(baseline, candidate)
        candidate = deepcopy(baseline)
        candidate['nativeVideoMetrics'][0]['encoderTargetKbps'] = 4000
        with self.assertRaises(ValueError): compare(baseline, candidate)

    def test_reconnecting_or_reconfiguring_cannot_hide_queueing(self):
        baseline = self.healthy()
        candidate = deepcopy(baseline)
        candidate['nativeVideoMetrics'].append(dict(candidate['nativeVideoMetrics'][0], conn=2))
        self.assertFalse(compare(baseline, candidate)['passed'])
        candidate = deepcopy(baseline)
        candidate['decoderReconfigurations'] = 1
        self.assertFalse(compare(baseline, candidate)['passed'])


if __name__ == '__main__': unittest.main()
