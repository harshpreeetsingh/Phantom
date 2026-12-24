import subprocess
import sys
import tempfile
from pathlib import Path

binary = Path(sys.argv[1]).resolve()


def run(*args):
    return subprocess.check_output([binary, *args], cwd=work, text=True, timeout=10)


with tempfile.TemporaryDirectory() as work:
    plan = run('plan', 'touch marker')
    assert '--network=none' in plan and '--read-only' in plan
    assert not Path(work, 'marker').exists()
