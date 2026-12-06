from __future__ import annotations

import glob
import sys
from pathlib import Path


def ensure_harness_env() -> None:
    try:
        import jsonschema  # noqa: F401
        return
    except ImportError:
        root = Path(__file__).resolve().parents[1]
        for venv_site in glob.glob(str(root / ".artifacts/ci/harness-venv/lib/python*/site-packages")):
            if venv_site not in sys.path:
                sys.path.insert(0, venv_site)
                break


ensure_harness_env()
