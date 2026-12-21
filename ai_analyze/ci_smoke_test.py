import contextlib
import io
import runpy
import sys
import types
from pathlib import Path

# Check that real modules and their dependencies can be imported.
import api_client
import conf_process

# Replace external functionality with mocks.
fake_conf = types.ModuleType("conf_process")
fake_conf.input = lambda name: "https://github.com/example/example"

fake_api = types.ModuleType("api_client")
fake_api.client = lambda key, url: "CI mock analysis result"

sys.modules["conf_process"] = fake_conf
sys.modules["api_client"] = fake_api

sys.argv = ["main.py", "--name", "ci-test"]
sys.stdin = io.StringIO("ci-mock-key")

output = io.StringIO()

with contextlib.redirect_stdout(output):
    runpy.run_path(
        str(Path(__file__).with_name("main.py")),
        run_name="__main__"
    )

assert output.getvalue().strip() == "CI mock analysis result"

print("Python AI entrypoint smoke test passed!")
