const SEVERITIES = ['critical', 'high', 'medium', 'low', 'informational'];

export function escapeHtml(value) {
  return String(value ?? '').replace(/[&<>"']/g, (char) => ({
    '&': '&amp;',
    '<': '&lt;',
    '>': '&gt;',
    '"': '&quot;',
    "'": '&#39;',
  })[char]);
}

export function formatBytes(bytes) {
  const value = Number(bytes);
  if (!Number.isFinite(value) || value <= 0) return '0 B';
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  let amount = value;
  let index = 0;
  while (amount >= 1024 && index < units.length - 1) {
    amount /= 1024;
    index += 1;
  }
  const fixed = index === 0 ? String(Math.round(amount)) : amount >= 100 ? amount.toFixed(0) : amount.toFixed(1);
  return `${fixed} ${units[index]}`;
}

export function formatDateTime(value) {
  if (!value) return 'Not supplied';
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return String(value);
  const pad = (part) => String(part).padStart(2, '0');
  return `${date.getUTCFullYear()}-${pad(date.getUTCMonth() + 1)}-${pad(date.getUTCDate())} ${pad(date.getUTCHours())}:${pad(date.getUTCMinutes())} UTC`;
}

export function severityKey(value) {
  const key = String(value ?? '').trim().toLowerCase();
  return SEVERITIES.includes(key) ? key : 'unknown';
}

export function severityLabel(value) {
  const key = severityKey(value);
  return key === 'unknown' ? 'UNKNOWN' : key.toUpperCase();
}

export function confidencePercent(value) {
  const number = Number(value);
  if (!Number.isFinite(number)) return 0;
  return Math.max(0, Math.min(100, Math.round(number)));
}

export function validateIoctlInput(input) {
  const value = String(input ?? '').trim();
  if (!value || value.length > 10) return false;
  if (/^0[xX][0-9a-fA-F]{1,8}$/.test(value)) return true;
  if (/^[0-9]{1,10}$/.test(value)) {
    const number = Number(value);
    return Number.isInteger(number) && number >= 0 && number <= 0xffffffff;
  }
  return false;
}

export function truncateMiddle(value, maxLength = 24) {
  const text = String(value ?? '');
  if (text.length <= maxLength) return text;
  const keep = Math.max(4, maxLength - 1);
  const head = Math.ceil(keep / 2);
  const tail = Math.floor(keep / 2);
  return `${text.slice(0, head)}…${text.slice(text.length - tail)}`;
}

export function matchesText(haystack, needle) {
  const query = String(needle ?? '').trim().toLowerCase();
  if (!query) return true;
  return String(haystack ?? '').toLowerCase().includes(query);
}

export function clampPercent(part, total) {
  const numerator = Number(part);
  const denominator = Number(total);
  if (!Number.isFinite(numerator) || !Number.isFinite(denominator) || denominator <= 0) return 0;
  return Math.max(0, Math.min(100, Math.round((numerator / denominator) * 100)));
}

export function scoreTone(score) {
  const value = Number(score);
  if (!Number.isFinite(value) || value <= 9) return 'low';
  if (value <= 29) return 'moderate';
  if (value <= 59) return 'high';
  return 'urgent';
}

export function buildReportFilename(caseId, extension) {
  const safeCase = String(caseId ?? '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '') || 'case';
  const safeExtension = String(extension ?? 'json').toLowerCase().replace(/[^a-z0-9]/g, '') || 'json';
  return `kernellab-${safeCase}-report.${safeExtension}`;
}
