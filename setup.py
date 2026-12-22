"""Build Rust once for source installs. Wheels run without a Rust toolchain."""
from pathlib import Path
from setuptools import setup
from setuptools.command.build_py import build_py
import subprocess
import shutil

class Build(build_py):
    def run(self):
        core = Path("python/lipikhol/lipikhol.wasm")
        if not core.exists():
            subprocess.run(["cargo", "build", "--locked", "--lib", "--target",
                            "wasm32-unknown-unknown", "--profile", "wasm"], check=True)
            shutil.copyfile("target/wasm32-unknown-unknown/wasm/lipikhol.wasm", core)
        super().run()

setup(cmdclass={"build_py": Build})
