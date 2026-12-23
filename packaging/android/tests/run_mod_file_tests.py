#!/usr/bin/env python3
"""Host-JVM tests of ModFile.java, which has no Android classes. Set JAVA_HOME."""
import os
import subprocess
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
java = Path(os.environ["JAVA_HOME"]) / "bin"
with tempfile.TemporaryDirectory(prefix="horizon-mod-file-tests-") as directory:
    sources = [str(HERE.parent / "java/dev/horizonlab/horizon/ModFile.java"), str(HERE / "ModFileTest.java")]
    subprocess.run([str(java / "javac"), "--release", "8", "-Xlint:-options", "-encoding", "UTF-8", "-d", directory, *sources], check=True)
    subprocess.run([str(java / "java"), "-ea", "-Djava.io.tmpdir=" + directory, "-cp", directory, "dev.horizonlab.horizon.ModFileTest"], check=True, timeout=60)
