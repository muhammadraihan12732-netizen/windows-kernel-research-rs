import test from 'node:test';
import assert from 'node:assert/strict';
import { barRows, computeDonutGeometry, donutChart } from '../charts.js';

test('computeDonutGeometry splits circles proportionally', () => {
  const geometry = computeDonutGeometry([1, 1, 2], 42);
  assert.equal(geometry.total, 4);
  assert.ok(Math.abs(geometry.circumference - 2 * Math.PI * 42) < 1e-9);
  assert.ok(Math.abs(geometry.segments[0].length - geometry.circumference / 4) < 1e-9);
  assert.equal(geometry.segments[0].offset, 0);
  assert.ok(Math.abs(geometry.segments[2].offset + geometry.circumference / 2) < 1e-9);
  assert.equal(geometry.segments[2].percent, 50);
});

test('computeDonutGeometry handles empty and invalid values', () => {
  const geometry = computeDonutGeometry([0, -1, 'bad'], 42);
  assert.equal(geometry.total, 0);
  assert.ok(geometry.segments.every((segment) => segment.length === 0 && segment.offset === 0));
});

test('donutChart renders accessible svg with escaped labels', () => {
  const html = donutChart(
    [
      { label: 'High', value: 2, tone: 'high' },
      { label: 'Low', value: 2, tone: 'low' },
    ],
    { centerValue: '45', centerLabel: 'RISK <SCORE>', ariaLabel: 'Severity "mix"' },
  );
  assert.ok(html.startsWith('<svg class="donut"'));
  assert.ok(html.includes('aria-label="Severity &quot;mix&quot;"'));
  assert.ok(html.includes('class="donut-seg tone-high"'));
  assert.ok(html.includes('class="donut-seg tone-low"'));
  assert.ok(html.includes('RISK &lt;SCORE&gt;'));
  assert.ok(html.includes('>45<'));
});

test('donutChart renders an empty ring for zero totals', () => {
  const html = donutChart([{ label: 'None', value: 0, tone: 'unknown' }]);
  assert.ok(html.includes('donut-empty'));
  assert.ok(!html.includes('donut-seg'));
});

test('barRows escapes labels and clamps max', () => {
  const html = barRows([{ name: '<script>', count: 2 }, { name: 'drivers', count: 5 }]);
  assert.ok(html.includes('&lt;script&gt;'));
  assert.ok(!html.includes('<script>'));
  assert.ok(html.includes('max="5"'));
  assert.ok(html.includes('value="5"'));
  const custom = barRows([{ name: 'a', count: 65536 }], { format: (value) => `${value} B` });
  assert.ok(custom.includes('65536 B'));
  assert.ok(barRows([], { emptyText: 'Kosong' }).includes('Kosong'));
});
