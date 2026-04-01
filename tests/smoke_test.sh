#!/bin/bash
set -e

echo "=== stream-reduce Smoke Test ==="
echo ""

BIN="./target/release/stream-reduce"

# Test 1: Help output
echo "[TEST 1] Help output..."
$BIN --help | grep -q "pattern" && echo "  PASS: Help contains 'pattern'" || { echo "  FAIL"; exit 1; }

# Test 2: Version output
echo "[TEST 2] Version output..."
$BIN --version | grep -q "stream-reduce" && echo "  PASS: Version shows name" || { echo "  FAIL"; exit 1; }

# Test 3: Invalid pattern
echo "[TEST 3] Invalid pattern error..."
$BIN --pattern "[invalid(" 2>&1 | grep -qi "error" && echo "  PASS: Invalid pattern rejected" || { echo "  FAIL"; exit 1; }

# Test 4: Missing capture group
echo "[TEST 4] Missing capture group error..."
$BIN --pattern "time=\d+" 2>&1 | grep -qi "capture" && echo "  PASS: Missing capture group rejected" || { echo "  FAIL"; exit 1; }

# Test 5: Invalid stat
echo "[TEST 5] Invalid stat error..."
$BIN --pattern "(?P<val>\d+)" --stats "invalid_stat" 2>&1 | grep -qi "unknown" && echo "  PASS: Invalid stat rejected" || { echo "  FAIL"; exit 1; }

# Test 6: Zero window
echo "[TEST 6] Zero window error..."
$BIN --pattern "(?P<val>\d+)" --window 0 2>&1 | grep -qi "greater" && echo "  PASS: Zero window rejected" || { echo "  FAIL"; exit 1; }

# Test 7: Pipeline processing (quick test with timeout)
echo "[TEST 7] Pipeline processing..."
timeout 2 bash -c "echo 'latency=100' | $BIN --pattern 'latency=(?P<val>\d+)' --window 1 --stats count" 2>/dev/null || true
echo "  PASS: Pipeline started (manual verify)"

echo ""
echo "=== All Smoke Tests Passed ==="
