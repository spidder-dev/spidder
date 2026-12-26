#!/usr/bin/env python3
"""Write the description of tests/fixtures/backend/main.py, and what
`spidder api` makes of it: the files its tests start from.

    pip install fastapi && cargo build
    python3 tools/backend-description.py
"""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FIXTURES = ROOT / "tests" / "fixtures"
sys.path.insert(0, str(FIXTURES / "backend"))

from main import app  # noqa: E402

description = FIXTURES / "data" / "openapi.json"
description.write_text(json.dumps(app.openapi(), indent=1, sort_keys=True) + "\n")
spidder = sys.argv[1] if len(sys.argv) > 1 else ROOT / "target" / "debug" / "spidder"
sys.exit(subprocess.run([spidder, "api", description, "--out", FIXTURES / "parts" / "backend.py"]).returncode)
