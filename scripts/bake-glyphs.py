#!/usr/bin/env python3
"""Bake SF-style symbols into assets/glyphs.png (optional; runtime uses a procedural atlas)."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets" / "glyphs.png"
print("Orchard Glass: export symbols from SFSymbols (Apple toolchain) or draw SVGs here.")
print(f"Output target: {OUT}")
print("See vendor/SFSymbols after running scripts/fetch-vendors.sh")