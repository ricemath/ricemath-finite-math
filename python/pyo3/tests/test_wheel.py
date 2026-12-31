# Copyright (c) 2026 Kevin J. Rice
"""Check the built wheel's ABI tag, installed typing files and version."""

import tomllib
from email.parser import Parser
from importlib.resources import files
from pathlib import Path
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[3]


def test_wheel() -> None:
    """Given one built wheel, when inspected, then ABI, contents and version agree."""
    wheels = list((ROOT / "target/pyo3/wheels").glob("*.whl"))
    assert len(wheels) == 1, f"expected one wheel, found {len(wheels)}"
    assert "-cp311-abi3-" in wheels[0].name
    cargo = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text())
    with ZipFile(wheels[0]) as wheel:
        names = wheel.namelist()
        catalog = (ROOT / "docs/assistant/functions.json").read_bytes()
        assert wheel.read("pyrmathfinitemath/assistant.json") == catalog
        assert files("pyrmathfinitemath").joinpath("assistant.json").read_bytes() == catalog
        assert any(
            Path(name).name.startswith("_native_pyo3") and name.endswith((".so", ".pyd"))
            for name in names
        )
        assert any(Path(name).name in {"_native_pyo3.pyi", "__init__.pyi"} for name in names)
        assert any(Path(name).name == "py.typed" for name in names)
        (metadata_name,) = [name for name in names if name.endswith(".dist-info/METADATA")]
        metadata = Parser().parsestr(wheel.read(metadata_name).decode())
        assert metadata["Version"] == cargo["package"]["version"]
        (wheel_name,) = [name for name in names if name.endswith(".dist-info/WHEEL")]
        tags = Parser().parsestr(wheel.read(wheel_name).decode()).get_all("Tag", [])
        assert any(tag.startswith("cp311-abi3-") for tag in tags)
