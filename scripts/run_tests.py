#!/usr/bin/env python3
"""Builds solix-standart and executes its solix-test suite in tests/ against the fresh build."""

from pathlib import Path
import subprocess
import sys
import tempfile

REPO_ROOT = Path(__file__).resolve().parent.parent
TESTS_DIR = REPO_ROOT / "tests"


def prepare_pkg_dir(temp_root: Path) -> Path:
    pkg_dir = temp_root / "packages"
    pkg_dir.mkdir(parents=True, exist_ok=True)
    return pkg_dir


def sync_built_solix(pkg_dir: Path) -> None:
    built_pkg = REPO_ROOT / "build" / "release" / "solix.slxp"
    if not built_pkg.is_file():
        raise AssertionError(f"Expected built package at {built_pkg}")
    subprocess.run(
        ["solix", "install", str(built_pkg), "--pkg-dir", str(pkg_dir), "--force"],
        check=True,
    )


def main() -> int:
    extra_args = sys.argv[1:]
    with tempfile.TemporaryDirectory(prefix="solix_standart_tests_") as temp_dir_name:
        pkg_dir = prepare_pkg_dir(Path(temp_dir_name))

        build_cmd = ["solix", "build", str(TESTS_DIR), "--profile", "test", "--pkg-dir", str(pkg_dir)]
        build_proc = subprocess.run(build_cmd)
        if build_proc.returncode != 0:
            return build_proc.returncode

        sync_built_solix(pkg_dir)

        run_cmd = ["solix", "run", str(TESTS_DIR), "--profile", "test", "--pkg-dir", str(pkg_dir)]
        if extra_args:
            run_cmd.append("--")
            run_cmd.extend(extra_args)
        run_proc = subprocess.run(run_cmd)
        return run_proc.returncode


if __name__ == "__main__":
    sys.exit(main())
