import test from 'node:test';
import assert from 'node:assert/strict';
import {
  buildReportFilename,
  clampPercent,
  confidencePercent,
  escapeHtml,
  formatBytes,
  formatDateTime,
  matchesText,
  scoreTone,
  severityKey,
  severityLabel,
  truncateMiddle,
  validateIoctlInput,
} from '../format.js';

test('escapeHtml neutralizes markup characters', () => {
  assert.equal(escapeHtml('<img src=x onerror="hack()">'), '&lt;img src=x onerror=&quot;hack()&quot;&gt;');
  assert.equal(escapeHtml("a & 'b'"), 'a &amp; &#39;b&#39;');
  assert.equal(escapeHtml(null), '');
});

test('formatBytes scales values and handles edge cases', () => {
  assert.equal(formatBytes(0), '0 B');
  assert.equal(formatBytes(-5), '0 B');
  assert.equal(formatBytes(512), '512 B');
  assert.equal(formatBytes(65536), '64.0 KB');
  assert.equal(formatBytes(12065536), '11.5 MB');
  assert.equal(formatBytes(1024 * 1024 * 200), '200 MB');
  assert.equal(formatBytes('nope'), '0 B');
});

test('formatDateTime renders UTC timestamps deterministically', () => {
  assert.equal(formatDateTime('2026-12-14T08:00:00Z'), '2026-12-14 08:00 UTC');
  assert.equal(formatDateTime(null), 'Not supplied');
  assert.equal(formatDateTime('not-a-date'), 'not-a-date');
});

test('severity helpers normalize values', () => {
  assert.equal(severityKey('HIGH'), 'high');
  assert.equal(severityKey('informational'), 'informational');
  assert.equal(severityKey('bogus'), 'unknown');
  assert.equal(severityLabel('critical'), 'CRITICAL');
  assert.equal(severityLabel('bogus'), 'UNKNOWN');
});

test('confidence and percentages stay bounded', () => {
  assert.equal(confidencePercent(65), 65);
  assert.equal(confidencePercent(150), 100);
  assert.equal(confidencePercent(-2), 0);
  assert.equal(confidencePercent('x'), 0);
  assert.equal(clampPercent(1, 4), 25);
  assert.equal(clampPercent(1, 0), 0);
});

test('validateIoctlInput mirrors backend parsing rules', () => {
  assert.equal(validateIoctlInput('0x222004'), true);
  assert.equal(validateIoctlInput('2236420'), true);
  assert.equal(validateIoctlInput('4294967295'), true);
  assert.equal(validateIoctlInput('4294967296'), false);
  assert.equal(validateIoctlInput('0xGG'), false);
  assert.equal(validateIoctlInput('0x'), false);
  assert.equal(validateIoctlInput(''), false);
  assert.equal(validateIoctlInput('0x123456789'), false);
});

test('text helpers behave predictably', () => {
  assert.equal(truncateMiddle('abcdefghijklmnopqrstuvwxyz', 10), 'abcde…wxyz');
  assert.equal(truncateMiddle('short', 10), 'short');
  assert.equal(matchesText('Training-Agent.exe', ' agent '), true);
  assert.equal(matchesText('Training-Agent.exe', 'driver'), false);
  assert.equal(matchesText('anything', '   '), true);
});

test('scoreTone maps score bands', () => {
  assert.equal(scoreTone(0), 'low');
  assert.equal(scoreTone(9), 'low');
  assert.equal(scoreTone(10), 'moderate');
  assert.equal(scoreTone(45), 'high');
  assert.equal(scoreTone(80), 'urgent');
});

test('buildReportFilename sanitizes case identifiers', () => {
  assert.equal(buildReportFilename('LAB-WIN-005', 'md'), 'kernellab-lab-win-005-report.md');
  assert.equal(buildReportFilename('../evil case', 'JSON'), 'kernellab-evil-case-report.json');
  assert.equal(buildReportFilename('', ''), 'kernellab-case-report.json');
});
