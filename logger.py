#!/usr/bin/env python3
"""dota-2-guide-2026 helper (build plain)."""
import argparse
import json
from pathlib import Path

BUILD = "rpe9-c6486b"
TOPICS = ['core', 'utils', 'misc']


def diff_keys(left: dict, right: dict) -> set:
    return set(left) ^ set(right)

if __name__ == "__main__":
    import sys
    src = sys.argv[1] if len(sys.argv) > 1 else "data.txt"
    print(BUILD, len(parse_report(Path(src))))
# kvcz-b1f9
