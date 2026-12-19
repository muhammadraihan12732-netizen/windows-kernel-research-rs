import { escapeHtml } from './format.js';

const TONES = ['critical', 'high', 'medium', 'low', 'informational', 'unknown', 'accent', 'success'];
const DEFAULT_RADIUS = 42;

function toneClass(tone) {
  return TONES.includes(tone) ? `tone-${tone}` : 'tone-unknown';
}

export function computeDonutGeometry(values, radius = DEFAULT_RADIUS) {
  const safeValues = values.map((value) => (Number.isFinite(Number(value)) && Number(value) > 0 ? Number(value) : 0));
  const total = safeValues.reduce((sum, value) => sum + value, 0);
  const circumference = 2 * Math.PI * radius;
  let consumed = 0;
  const segments = safeValues.map((value, index) => {
    const fraction = total > 0 ? value / total : 0;
    const length = fraction * circumference;
    const offset = total > 0 && consumed > 0 ? -consumed : 0;
    consumed += length;
    return {
      index,
      value,
      fraction,
      percent: Math.round(fraction * 100),
      length,
      offset,
    };
  });
  return { total, circumference, segments };
}

export function donutChart(segments, options = {}) {
  const radius = DEFAULT_RADIUS;
  const source = Array.isArray(segments) ? segments : [];
  const geometry = computeDonutGeometry(source.map((segment) => segment.value), radius);
  const label = escapeHtml(options.ariaLabel || 'Distribution chart');
  const centerValue = escapeHtml(options.centerValue ?? String(geometry.total));
  const centerLabel = escapeHtml(options.centerLabel ?? 'TOTAL');
  let ring = `<circle class="donut-empty" cx="60" cy="60" r="${radius}" fill="none" stroke-width="14"></circle>`;
  if (geometry.total > 0) {
    ring = geometry.segments.map((segment, index) => {
      const tone = source[index]?.tone || 'unknown';
      const gap = Math.max(0, geometry.circumference - segment.length);
      if (segment.length <= 0) return '';
      return `<circle class="donut-seg ${toneClass(tone)}" cx="60" cy="60" r="${radius}" fill="none" stroke-width="14" stroke-dasharray="${segment.length.toFixed(2)} ${gap.toFixed(2)}" stroke-dashoffset="${segment.offset.toFixed(2)}" transform="rotate(-90 60 60)"></circle>`;
    }).join('');
  }
  return `<svg class="donut" viewBox="0 0 120 120" role="img" aria-label="${label}">${ring}<text x="60" y="57" text-anchor="middle" class="donut-value">${centerValue}</text><text x="60" y="73" text-anchor="middle" class="donut-label">${centerLabel}</text></svg>`;
}

export function barRows(items, options = {}) {
  const source = Array.isArray(items) ? items : [];
  if (!source.length) {
    return `<p class="empty-inline">${escapeHtml(options.emptyText || 'No data available.')}</p>`;
  }
  const counts = source.map((item) => (Number.isFinite(Number(item.count)) ? Number(item.count) : 0));
  const max = Math.max(...counts, 1);
  const format = typeof options.format === 'function' ? options.format : (value) => String(value);
  const rows = source.map((item, index) => {
    const count = counts[index];
    const label = escapeHtml(item.name);
    return `<li class="bar-row">
      <div class="bar-row-head"><span class="bar-label">${label}</span><span class="bar-value">${escapeHtml(format(count))}</span></div>
      <progress class="bar-progress" max="${max}" value="${count}" aria-label="${label}: ${escapeHtml(format(count))}"></progress>
    </li>`;
  }).join('');
  return `<ul class="bar-list">${rows}</ul>`;
}
