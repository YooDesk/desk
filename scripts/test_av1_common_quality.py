import copy
import unittest
from av1_common_quality import compare, objective


class CommonQualityTest(unittest.TestCase):
    def setUp(self):
        self.row = {'report': 'fixture', 'width': 128, 'height': 128,
                    'metrics': {'actualEncoderThreads': 16, 'warmupFrames': 8, 'measuredFrames': 32,
                                'sourceSamples': [4096, 1024, 1024], 'sourceSquaredError': [100, 40, 30],
                                'encodedBytes': 1000, 'encodeMeanMs': 2}}

    def test_matching_objective_does_not_override_different_threads(self):
        candidate = copy.deepcopy(self.row)
        candidate['metrics']['actualEncoderThreads'] = 8
        result = compare(self.row, candidate)
        self.assertFalse(result['comparableConditions'])
        self.assertFalse(result['objectiveMatched'])
        self.assertIsNone(result['sharedToBaselineBytesRatio'])

    def test_cost_ratios_require_the_declared_objective_tolerance(self):
        self.assertTrue(compare(self.row, self.row)['objectiveMatched'])
        candidate = copy.deepcopy(self.row)
        candidate['metrics']['sourceSquaredError'][0] *= 2
        self.assertFalse(compare(self.row, candidate)['objectiveMatched'])
        self.assertIsNone(compare(self.row, candidate)['sharedToBaselineEncodeMeanRatio'])
        candidate['metrics']['sourceSamples'][0] = 0
        with self.assertRaises(ValueError):
            objective(candidate)


if __name__ == '__main__':
    unittest.main()
