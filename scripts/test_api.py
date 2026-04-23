#!/usr/bin/env python3
"""
Quick test: verify your OpenRouter API key works.
Run this BEFORE building the Rust app.

Usage:  python3 scripts/test_api.py
"""
import urllib.request
import urllib.error
import json
import os
import sys

# ── Load API key from .env ──────────────────────────────────────────
def load_env():
    env_path = os.path.join(os.path.dirname(__file__), "..", ".env")
    env_path = os.path.abspath(env_path)
    if not os.path.exists(env_path):
        print("✗ No .env file found at:", env_path)
        sys.exit(1)
    with open(env_path) as f:
        for line in f:
            line = line.strip()
            if line and not line.startswith("#") and "=" in line:
                k, v = line.split("=", 1)
                os.environ[k.strip()] = v.strip()

load_env()
API_KEY = os.environ.get("OPENROUTER_API_KEY", "")

if not API_KEY:
    print("✗ OPENROUTER_API_KEY not found in .env")
    sys.exit(1)

print(f"✓ Key loaded: {API_KEY[:12]}...{API_KEY[-4:]}")

# ── Test cases ─────────────────────────────────────────────────────
TESTS = [
    {
        "name": "Fix Grammar",
        "action": "fix",
        "input": "i dont know how to wrte this sentance proprely",
        "prompt": (
            "Fix all grammar, spelling, and punctuation errors in the following text.\n"
            "Return ONLY the corrected text with no explanations.\n\n"
            "Text: i dont know how to wrte this sentance proprely\nCorrected:"
        ),
    },
    {
        "name": "Rephrase",
        "action": "rephrase",
        "input": "The meeting was very very long and nobody understood what was happening.",
        "prompt": (
            "Rephrase the following text to be clearer and more natural.\n"
            "Maintain the same meaning and tone. Return ONLY the rephrased text.\n\n"
            "Text: The meeting was very very long and nobody understood what was happening.\n"
            "Rephrased:"
        ),
    },
    {
        "name": "Translate (to Spanish)",
        "action": "translate",
        "input": "Hello, how are you today?",
        "prompt": (
            "Translate the following text to Spanish.\n"
            "Return ONLY the translation, no explanations.\n\n"
            "Text: Hello, how are you today?\nTranslation:"
        ),
    },
]

# ── Call OpenRouter ─────────────────────────────────────────────────
def call_api(prompt):
    body = json.dumps({
        "model": "liquid/lfm-2.5-1.2b-instruct:free",
        "messages": [{"role": "user", "content": prompt}],
        "max_tokens": 256,
        "temperature": 0.3,
    }).encode()

    req = urllib.request.Request(
        "https://openrouter.ai/api/v1/chat/completions",
        data=body,
        headers={
            "Authorization": f"Bearer {API_KEY}",
            "Content-Type": "application/json",
            "HTTP-Referer": "https://spell.app",
            "X-Title": "Spell",
            "model": "liquid/lfm-2.5-1.2b-instruct:free",
        },
    )
    with urllib.request.urlopen(req, timeout=30) as resp:
        data = json.loads(resp.read())
    return (data["choices"][0]["message"]["content"] or "").strip()

# ── Run tests ───────────────────────────────────────────────────────
print("\n" + "="*55)
print("  Spell — OpenRouter API Test")
print("="*55)

passed = 0
for i, test in enumerate(TESTS, 1):
    print(f"\n[{i}/{len(TESTS)}] {test['name']}")
    print(f"  Input:  {test['input'][:60]}")
    try:
        result = call_api(test["prompt"])
        print(f"  Output: {result[:80]}")
        print(f"  ✓ PASSED")
        passed += 1
    except urllib.error.HTTPError as e:
        body = e.read().decode()
        print(f"  ✗ HTTP {e.code}: {body[:200]}")
    except Exception as e:
        print(f"  ✗ Error: {e}")

print("\n" + "="*55)
if passed == len(TESTS):
    print(f"  ✓ All {passed}/{len(TESTS)} tests passed — API is working!")
    print("  You're ready to build the app.")
else:
    print(f"  ✗ {passed}/{len(TESTS)} passed — fix errors above before building.")
print("="*55 + "\n")
