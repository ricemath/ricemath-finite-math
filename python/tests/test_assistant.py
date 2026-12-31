"""Check the assistant resource through the installed package interface."""

import json
from importlib.resources import files
from pathlib import Path


def test_assistant_resource() -> None:
    """Given a package, when its resource opens, then it matches the documented catalog."""
    resource = files("pyrmathfinitemath").joinpath("assistant.json").read_bytes()
    source = Path(__file__).resolve().parents[2] / "docs/assistant/functions.json"
    assert resource == source.read_bytes()
    assert json.loads(resource)["library"] == "pyrmathfinitemath"
