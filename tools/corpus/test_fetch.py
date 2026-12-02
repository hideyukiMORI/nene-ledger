"""取得失敗・再試行・既存ファイルの境界を、通信なしで確かめる。

実行: python3 -I -B -m unittest discover -s tools/corpus -p 'test_fetch.py'
"""

from contextlib import redirect_stderr, redirect_stdout
import importlib.util
import io
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location('corpus_fetch', Path(__file__).with_name('fetch.py'))
FETCH = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(FETCH)


class InterruptedResponse(io.BytesIO):
    def read(self, *args):
        raise OSError('simulated interrupted response')


class FetchTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        self.table = self.root / 'sources.tsv'
        self.table.write_text(
            'set\tfile\turl\tbytes\n'
            'sample\tone.csv\thttps://example.invalid/one.csv\t8\n', encoding='utf-8')
        self.target = self.root / 'data' / 'sample' / 'one.csv'

    def run_fetch(self):
        output = io.StringIO()
        with patch.object(sys, 'argv', ['fetch.py', str(self.root / 'data'),
                                       '--sources', str(self.table)]):
            with redirect_stdout(output), redirect_stderr(output):
                code = FETCH.main()
        return code, output.getvalue()

    def test_interrupted_download_can_be_retried_without_partial_cache(self):
        with patch.object(FETCH.urllib.request, 'urlopen',
                          side_effect=[InterruptedResponse(), io.BytesIO(b'a,b\n1,2\n')]) as request:
            code, output = self.run_fetch()
            self.assertEqual(code, 1, output)
            self.assertFalse(self.target.exists())
            self.assertEqual(list(self.target.parent.iterdir()), [])
            code, output = self.run_fetch()
            self.assertEqual(code, 0, output)
            self.assertEqual(request.call_count, 2)
        self.assertEqual(self.target.read_bytes(), b'a,b\n1,2\n')
        self.assertEqual(list(self.target.parent.iterdir()), [self.target])

    def test_failed_final_replace_removes_temporary_file(self):
        with patch.object(FETCH.urllib.request, 'urlopen', return_value=io.BytesIO(b'a,b\n1,2\n')):
            with patch.object(FETCH.os, 'replace', side_effect=OSError('cannot finalize')):
                code, output = self.run_fetch()
        self.assertEqual(code, 1, output)
        self.assertFalse(self.target.exists())
        self.assertEqual(list(self.target.parent.iterdir()), [])

    def test_existing_file_is_kept_without_request(self):
        self.target.parent.mkdir(parents=True)
        self.target.write_bytes(b'a,b\n3,4\n')
        with patch.object(FETCH.urllib.request, 'urlopen') as request:
            code, output = self.run_fetch()
            request.assert_not_called()
        self.assertEqual(code, 0, output)
        self.assertEqual(self.target.read_bytes(), b'a,b\n3,4\n')
        self.assertIn('既にある 1', output)

    def test_complete_changed_size_is_reported_and_kept(self):
        data = b'a,b\nlong,changed\n'
        with patch.object(FETCH.urllib.request, 'urlopen', return_value=io.BytesIO(data)):
            code, output = self.run_fetch()
        self.assertEqual(code, 0, output)
        self.assertEqual(self.target.read_bytes(), data)
        self.assertIn('大きさが違う 1', output)
        self.assertEqual(list(self.target.parent.iterdir()), [self.target])


if __name__ == '__main__':
    unittest.main()
