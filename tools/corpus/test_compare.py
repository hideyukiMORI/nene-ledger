"""compare.py の終了コードを、小さなCSVと偽CLIのプロセス境界で確かめる。

実行: python3 -I -B -m unittest discover -s tools/corpus -p 'test_*.py'
"""

import csv
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

COMPARE = Path(__file__).with_name('compare.py')


class CompareExitTests(unittest.TestCase):
    def run_comparison(self, output='a,b\n1,2\n', code=0,
                       present=True, encoding='utf-8'):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            corpus = root / 'data' / 'sample'
            corpus.mkdir(parents=True)
            if present:
                (corpus / 'one.csv').write_bytes(b'a,b\n1,2\n')
            table = root / 'sources.tsv'
            with table.open('w', newline='', encoding='utf-8') as stream:
                writer = csv.writer(stream, delimiter='\t')
                writer.writerow(['set', 'file', 'url', 'bytes', 'encoding',
                                 'delimiter', 'expected_at_fixture'])
                writer.writerow(['sample', 'one.csv', '-', '8', encoding, ',', 'exact'])
            binary = root / 'fake-cli'
            binary.write_text(
                f'#!{sys.executable}\nimport sys\n'
                f'sys.stdout.write({output!r})\nsys.exit({code})\n', encoding='utf-8')
            binary.chmod(0o755)
            return subprocess.run(
                [sys.executable, '-I', str(COMPARE), str(root / 'data'),
                 '--sources', str(table), '--binary', str(binary), '--jobs', '1'],
                capture_output=True, text=True, check=False, timeout=10)

    def test_exact_values_succeed(self):
        result = self.run_comparison()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('exact 1', result.stdout)

    def test_different_values_fail(self):
        result = self.run_comparison(output='a,b\n1,wrong\n')
        self.assertEqual(result.returncode, 1, result.stderr)
        self.assertIn('MISMATCH 1', result.stdout)

    def test_cli_failure_fails_even_when_stdout_matches(self):
        result = self.run_comparison(code=7)
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn('FAIL7 1', result.stdout)

    def test_absent_data_remains_skipped(self):
        result = self.run_comparison(present=False)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('absent 1', result.stdout)

    def test_unknown_encoding_remains_explicitly_excluded(self):
        result = self.run_comparison(encoding='not-an-encoding')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('unknown-encoding 1', result.stdout)


if __name__ == '__main__':
    unittest.main()
