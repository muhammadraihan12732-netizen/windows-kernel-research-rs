import {
  buildReportFilename,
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
} from './format.js';
import { barRows, donutChart } from './charts.js';

const VIEW_TITLES = {
  overview: 'Overview',
  findings: 'Temuan',
  processes: 'Peta Proses',
  evidence: 'Evidence',
  ioctl: 'IOCTL Lab',
  report: 'Laporan',
};

const SEVERITY_ORDER = ['critical', 'high', 'medium', 'low', 'informational'];
const SEVERITY_TONES = {
  critical: 'critical',
  high: 'high',
  medium: 'medium',
  low: 'low',
  informational: 'informational',
};
const SCORE_TONE_CLASS = { low: 'low', moderate: 'medium', high: 'high', urgent: 'critical' };
const THEME_KEY = 'kernellab.studio.theme';
const IOCTL_HISTORY_KEY = 'kernellab.studio.ioctl.v1';
const SEARCH_KINDS = ['process', 'scanned_process', 'driver', 'kernel_module', 'network', 'module'];
const SEARCH_KIND_LABELS = {
  process: 'Proses',
  scanned_process: 'Proses (scan-only)',
  driver: 'Driver',
  kernel_module: 'Kernel module',
  network: 'Koneksi jaringan',
  module: 'Modul riset',
};
const IOCTL_EXAMPLES = ['0x222004', '0x80002000', '0x0022E004', '2236420'];
const EVIDENCE_TABS = [
  { id: 'processes', label: 'Processes' },
  { id: 'scanned', label: 'Scanned processes' },
  { id: 'modules', label: 'Kernel modules' },
  { id: 'drivers', label: 'Drivers' },
  { id: 'network', label: 'Network' },
];

const state = {
  connection: 'loading',
  errors: [],
  route: 'overview',
  health: null,
  overview: null,
  modules: null,
  evidence: null,
  findings: null,
  analytics: null,
  report: null,
  reportMarkdown: null,
  reportMarkdownError: null,
  activity: [],
  ioctl: {
    input: '',
    loading: false,
    result: null,
    error: null,
    history: loadHistory(),
  },
  search: {
    open: false,
    query: '',
    loading: false,
    response: null,
    error: null,
    timer: null,
    requestId: 0,
  },
};

const ui = {
  findingsSeverity: 'all',
  findingsRule: 'all',
  findingsQuery: '',
  evidenceTab: 'processes',
  evidenceQuery: '',
};

const viewEl = document.getElementById('view');
const searchOverlay = document.getElementById('searchOverlay');
const searchInput = document.getElementById('searchInput');

/* ---------- Storage and small helpers ---------- */

function loadHistory() {
  try {
    const raw = window.localStorage.getItem(IOCTL_HISTORY_KEY);
    const parsed = raw ? JSON.parse(raw) : [];
    return Array.isArray(parsed) ? parsed.filter((item) => typeof item === 'string').slice(0, 8) : [];
  } catch {
    return [];
  }
}

function saveHistory() {
  try {
    window.localStorage.setItem(IOCTL_HISTORY_KEY, JSON.stringify(state.ioctl.history));
  } catch {
    /* storage may be unavailable in private mode */
  }
}

function showToast(message, tone = 'success') {
  const el = document.getElementById('toast');
  if (!el) return;
  el.textContent = message;
  el.dataset.tone = tone;
  el.classList.add('show');
  window.clearTimeout(showToast.timer);
  showToast.timer = window.setTimeout(() => el.classList.remove('show'), 2800);
}

function recordActivity(title, detail) {
  state.activity.unshift({ title, detail, time: new Date() });
  state.activity = state.activity.slice(0, 12);
  if (state.route === 'overview') render();
}

function currentRoute() {
  const raw = window.location.hash.replace(/^#\/?/, '').split('?')[0];
  return Object.prototype.hasOwnProperty.call(VIEW_TITLES, raw) ? raw : 'overview';
}

function refreshBadge(severity) {
  const key = severityKey(severity);
  return `<span class="badge sev-${key}">${escapeHtml(severityLabel(severity))}</span>`;
}

function localTime(date) {
  try {
    return date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' });
  } catch {
    return '--:--';
  }
}

/* ---------- API access ---------- */

async function apiGet(path) {
  const controller = new AbortController();
  const timer = window.setTimeout(() => controller.abort(), 8000);
  try {
    const response = await fetch(path, {
      method: 'GET',
      headers: { Accept: 'application/json' },
      cache: 'no-store',
      signal: controller.signal,
    });
    const contentType = response.headers.get('content-type') || '';
    if (!contentType.includes('application/json')) {
      throw new Error(`Respons tidak terduga dari ${path}`);
    }
    const data = await response.json();
    if (!response.ok) throw new Error(data.error || `HTTP ${response.status}`);
    return data;
  } catch (error) {
    if (error && error.name === 'AbortError') throw new Error(`Permintaan timeout: ${path}`);
    throw error;
  } finally {
    window.clearTimeout(timer);
  }
}

async function loadAll({ announce = false } = {}) {
  state.connection = 'loading';
  updateChrome();
  const requests = [
    ['health', '/api/health'],
    ['overview', '/api/overview'],
    ['modules', '/api/modules'],
    ['evidence', '/api/evidence'],
    ['findings', '/api/findings'],
    ['analytics', '/api/analytics'],
    ['report', '/api/report'],
  ];
  const results = await Promise.allSettled(requests.map(([, url]) => apiGet(url)));
  const errors = [];
  let succeeded = 0;
  results.forEach((result, index) => {
    const key = requests[index][0];
    if (result.status === 'fulfilled') {
      state[key] = result.value;
      succeeded += 1;
    } else {
      errors.push(`${key}: ${result.reason?.message || 'gagal dimuat'}`);
    }
  });
  state.errors = errors;
  if (errors.length === 0) state.connection = 'online';
  else if (succeeded > 0) state.connection = 'degraded';
  else state.connection = 'offline';

  render();
  if (state.route === 'report') loadReportMarkdown();

  if (announce) {
    if (errors.length === 0) {
      recordActivity('Data dimuat ulang', `${succeeded} endpoint lokal tersinkron`);
      showToast('Data berhasil dimuat ulang.', 'success');
    } else {
      showToast('Sebagian data gagal dimuat. Periksa backend lokal.', 'warn');
    }
  } else if (errors.length > 0 && succeeded === 0) {
    showToast('Tidak dapat terhubung ke lab-backend lokal.', 'error');
  } else if (errors.length === 0) {
    recordActivity('Studio dimulai', 'Snapshot evidence sintetis dimuat dari API lokal');
  }
}

/* ---------- Theme, clock, chrome ---------- */

function applyTheme(theme) {
  const value = theme === 'light' ? 'light' : 'dark';
  document.documentElement.dataset.theme = value;
  const button = document.getElementById('themeBtn');
  if (button) {
    const label = value === 'light' ? 'Aktifkan tema gelap' : 'Aktifkan tema terang';
    button.setAttribute('aria-label', label);
    button.setAttribute('title', label);
  }
}

function initTheme() {
  let saved = null;
  try {
    saved = window.localStorage.getItem(THEME_KEY);
  } catch {
    saved = null;
  }
  applyTheme(saved === 'light' ? 'light' : 'dark');
}

function toggleTheme() {
  const next = document.documentElement.dataset.theme === 'light' ? 'dark' : 'light';
  applyTheme(next);
  try {
    window.localStorage.setItem(THEME_KEY, next);
  } catch {
    /* ignore */
  }
}

function updateClock() {
  const el = document.getElementById('liveClock');
  if (el) el.textContent = new Date().toLocaleTimeString([], { hour12: false });
}

function updateChrome() {
  const title = VIEW_TITLES[state.route] || 'Overview';
  const section = document.getElementById('currentSection');
  if (section) section.textContent = title;

  document.querySelectorAll('.nav-link').forEach((link) => {
    const active = link.dataset.view === state.route;
    link.classList.toggle('active', active);
    if (active) link.setAttribute('aria-current', 'page');
    else link.removeAttribute('aria-current');
  });

  const caseId = state.overview?.evidence_case
    || state.analytics?.case_id
    || state.evidence?.metadata?.case_id
    || '—';
  const caseEl = document.getElementById('topbarCase');
  if (caseEl) caseEl.textContent = caseId;

  const versionEl = document.getElementById('sideVersion');
  if (versionEl && state.health?.version) versionEl.textContent = `v${state.health.version}`;

  const statusEl = document.getElementById('apiStatus');
  const statusLabel = document.getElementById('apiStatusLabel');
  if (statusEl && statusLabel) {
    statusEl.dataset.status = state.connection;
    statusLabel.textContent = {
      loading: 'Memuat…',
      online: 'Online · read-only',
      degraded: 'Degraded',
      offline: 'Offline',
    }[state.connection] || 'Memuat…';
  }

  document.title = `${title} · KernelLab Studio`;
}

/* ---------- Overview ---------- */

function errorBanner() {
  if (!state.errors.length) return '';
  return `<div class="error-banner" role="alert">
    <div><strong>Sebagian endpoint gagal dimuat.</strong><ul>${state.errors.map((error) => `<li>${escapeHtml(error)}</li>`).join('')}</ul></div>
    <button class="btn btn-sm" type="button" data-action="retry">Coba lagi</button>
  </div>`;
}

function viewOverview() {
  const overview = state.overview;
  const analytics = state.analytics;
  const findings = state.findings;
  const modules = state.modules || [];
  if (!overview || !analytics || !findings) {
    return `${errorBanner()}<div class="empty-state"><strong>Data overview belum tersedia.</strong>Pastikan lab-backend berjalan di 127.0.0.1:8787 lalu muat ulang.</div>`;
  }
  const counts = findings.counts;
  const toneClass = SCORE_TONE_CLASS[scoreTone(analytics.overall_score)] || 'low';
  const interpretation = String(analytics.score_interpretation || '').replace(/_/g, ' ');
  const metadata = state.evidence?.metadata || {};
  const severitySegments = SEVERITY_ORDER.map((severity) => ({
    label: severity,
    value: counts[severity] || 0,
    tone: SEVERITY_TONES[severity],
  }));
  const legend = severitySegments.map((segment) => `<li class="legend-item">
      <span class="legend-swatch tone-${segment.tone}"></span>
      <span class="legend-label">${escapeHtml(segment.label)}</span>
      <span class="legend-value">${segment.value}</span>
    </li>`).join('');

  const protocolHint = (analytics.network_protocols || [])
    .map((item) => `${item.name} ${item.count}`)
    .join(' · ') || 'Tidak ada koneksi';

  const kpis = [
    {
      label: 'Risk score',
      value: analytics.overall_score,
      hint: interpretation || 'review priority',
      tone: toneClass,
    },
    {
      label: 'Temuan',
      value: counts.total,
      hint: `${counts.high} high · ${counts.medium} medium · ${counts.low} low`,
      tone: 'accent2',
    },
    {
      label: 'Drivers',
      value: overview.driver_count,
      hint: `${overview.missing_driver_images} tanpa image path`,
      tone: 'high',
    },
    {
      label: 'Processes',
      value: overview.process_count,
      hint: `${overview.scanned_process_count} scanned records`,
      tone: 'low',
    },
    {
      label: 'Kernel modules',
      value: overview.kernel_module_count,
      hint: `${formatBytes(analytics.kernel_module_bytes)} total ukuran`,
      tone: 'success',
    },
    {
      label: 'Koneksi jaringan',
      value: overview.network_connection_count,
      hint: protocolHint,
      tone: 'accent',
    },
  ];

  const topFindings = findings.findings.slice(0, 3).map((finding) => `
    <article class="finding-card sev-${severityKey(finding.severity)}">
      <div class="finding-head">
        <div class="finding-tags">${refreshBadge(finding.severity)}<span class="rule-id">${escapeHtml(finding.rule_id)}</span></div>
        <span class="confidence-tag">confidence ${confidencePercent(finding.confidence)}%</span>
      </div>
      <h3 class="finding-title">${escapeHtml(finding.title)}</h3>
      <p class="finding-desc">${escapeHtml(finding.description)}</p>
    </article>`).join('');

  const moduleList = modules.length
    ? modules.map((module) => {
      const statusKey = ['ready', 'review', 'planned'].includes(String(module.status).toLowerCase())
        ? String(module.status).toLowerCase()
        : 'planned';
      return `<div class="module-card">
        <span class="module-id">${escapeHtml(module.id)}</span>
        <div class="module-main">
          <div class="module-top">
            <span class="module-name">${escapeHtml(module.name)}</span>
            <span class="badge status-${statusKey}">${escapeHtml(statusKey)}</span>
          </div>
          <div class="module-kind">${escapeHtml(module.kind)}</div>
          <p class="module-desc">${escapeHtml(module.description)}</p>
        </div>
      </div>`;
    }).join('')
    : '<p class="empty-inline">Metadata modul tidak tersedia.</p>';

  const activity = state.activity.length
    ? `<ul class="activity-list">${state.activity.slice(0, 6).map((entry) => `
        <li class="activity-item">
          <span class="activity-dot" aria-hidden="true"></span>
          <span class="activity-main"><strong>${escapeHtml(entry.title)}</strong><small>${escapeHtml(entry.detail)}</small></span>
          <time class="activity-time">${escapeHtml(localTime(entry.time))}</time>
        </li>`).join('')}</ul>`
    : '<p class="empty-inline">Belum ada aktivitas pada sesi ini.</p>';

  return `
    ${errorBanner()}
    <section class="hero-panel">
      <div class="hero-copy">
        <div class="eyebrow"><i aria-hidden="true"></i> Synthetic evidence · read-only workspace</div>
        <h1 class="hero-title">KernelLab <em>Studio</em></h1>
        <p>Konsol riset defensif untuk menelusuri temuan forensik memori, pohon proses, integritas driver, dan desain IOCTL dari evidence sintetis yang dilayani backend Rust lokal.</p>
        <div class="hero-meta">
          <span><i aria-hidden="true"></i> ${escapeHtml(metadata.operating_system || overview.os || 'Windows')}</span>
          <span><i aria-hidden="true"></i> Akuisisi ${escapeHtml(formatDateTime(metadata.acquisition_time))}</span>
          <span><i aria-hidden="true"></i> ${escapeHtml(metadata.analysis_tool || 'Offline analysis')} ${escapeHtml(metadata.analysis_version || '')}</span>
        </div>
        <div class="hero-actions">
          <a class="btn btn-primary" href="#/findings">Lihat ${counts.total} temuan</a>
          <a class="btn" href="#/report">Buka laporan</a>
          <button class="btn" type="button" data-action="open-search">Cari evidence</button>
        </div>
      </div>
      <div class="hero-side">
        <div class="hero-score-card">
          <div class="hero-score-num">${analytics.overall_score}</div>
          <div class="hero-score-meta">
            <b>Overall review score</b>
            <span>${escapeHtml(interpretation)}</span>
          </div>
        </div>
        <div class="hero-facts">
          <div class="hero-fact"><small>Case ID</small><b>${escapeHtml(metadata.case_id || overview.evidence_case)}</b></div>
          <div class="hero-fact"><small>Sumber data</small><b>${escapeHtml(overview.data_source || 'synthetic')}</b></div>
          <div class="hero-fact"><small>Read only</small><b>${state.health?.read_only !== false ? 'Ya' : 'Tidak'}</b></div>
          <div class="hero-fact"><small>Backend</small><b>Rust v${escapeHtml(state.health?.version || '0.1.0')}</b></div>
        </div>
      </div>
    </section>

    <div class="section-head">
      <div><div class="eyebrow">Snapshot</div><h2>Ringkasan evidence</h2><p>Angka dihitung langsung dari endpoint lokal lab-backend.</p></div>
    </div>
    <section class="kpi-grid" aria-label="Statistik utama">
      ${kpis.map((kpi) => `<article class="kpi-card tone-${kpi.tone}">
        <span class="kpi-label">${escapeHtml(kpi.label)}</span>
        <strong class="kpi-value">${escapeHtml(kpi.value)}</strong>
        <span class="kpi-hint">${escapeHtml(kpi.hint)}</span>
      </article>`).join('')}
    </section>

    <div class="section-head">
      <div><div class="eyebrow">Analitik</div><h2>Distribusi & metadata</h2></div>
    </div>
    <div class="grid grid-2">
      <section class="panel">
        <div class="panel-head"><div><div class="panel-title">Severity findings</div><div class="panel-sub">Berdasarkan rules engine module-05</div></div><span class="badge sev-${toneClass}">score ${analytics.overall_score}</span></div>
        <div class="panel-body">
          <div class="donut-layout">
            <div class="donut-wrap">${donutChart(severitySegments, { centerValue: String(counts.total), centerLabel: 'FINDINGS', ariaLabel: 'Distribusi severity temuan' })}</div>
            <ul class="legend">${legend}</ul>
          </div>
        </div>
        <div class="panel-foot"><span>Statis · tidak mengirim request ke device</span><span>GET /api/findings</span></div>
      </section>

      <section class="panel">
        <div class="panel-head"><div><div class="panel-title">Metadata evidence</div><div class="panel-sub">Fixture sintetis yang di-bundle ke backend</div></div></div>
        <div class="panel-body">
          <dl class="meta-grid">
            <div><dt>Case ID</dt><dd class="mono">${escapeHtml(metadata.case_id || '—')}</dd></div>
            <div><dt>Source file</dt><dd class="mono">${escapeHtml(metadata.source_file || '—')}</dd></div>
            <div><dt>Operating system</dt><dd>${escapeHtml(metadata.operating_system || overview.os || '—')}</dd></div>
            <div><dt>Acquisition time</dt><dd>${escapeHtml(formatDateTime(metadata.acquisition_time))}</dd></div>
            <div><dt>Analysis tool</dt><dd>${escapeHtml(metadata.analysis_tool || '—')} ${escapeHtml(metadata.analysis_version || '')}</dd></div>
            <div><dt>Notes</dt><dd>${escapeHtml(metadata.notes || '—')}</dd></div>
            <div class="span-2"><dt>Total ukuran tercatat</dt><dd>Kernel modules ${escapeHtml(formatBytes(analytics.kernel_module_bytes))} · drivers ${escapeHtml(formatBytes(analytics.driver_bytes))}</dd></div>
          </dl>
        </div>
        <div class="panel-foot"><span>GET /api/evidence</span><span>Synthetic training evidence</span></div>
      </section>
    </div>

    <div class="section-head">
      <div><div class="eyebrow">Prioritas</div><h2>Temuan teratas</h2></div>
      <a class="btn btn-sm" href="#/findings">Semua temuan →</a>
    </div>
    <div class="findings-list">${topFindings || '<div class="empty-state">Tidak ada temuan.</div>'}</div>

    <div class="section-head">
      <div><div class="eyebrow">Kapabilitas</div><h2>Modul riset & aktivitas</h2></div>
    </div>
    <div class="grid grid-2">
      <section class="panel">
        <div class="panel-head"><div><div class="panel-title">Modul riset</div><div class="panel-sub">${modules.length} modul terdaftar di backend</div></div></div>
        <div class="panel-body"><div class="module-list">${moduleList}</div></div>
      </section>
      <section class="panel">
        <div class="panel-head"><div><div class="panel-title">Aktivitas sesi</div><div class="panel-sub">Hanya tersimpan di memori browser</div></div></div>
        <div class="panel-body">${activity}</div>
      </section>
    </div>
  `;
}

/* ---------- Findings ---------- */

function viewFindings() {
  if (!state.findings) {
    return `${errorBanner()}<div class="empty-state"><strong>Data temuan belum tersedia.</strong>Muat ulang halaman untuk mencoba lagi.</div>`;
  }
  const findings = state.findings;
  const counts = findings.counts;
  const rules = [...new Set(findings.findings.map((finding) => finding.rule_id))].sort();
  if (ui.findingsRule !== 'all' && !rules.includes(ui.findingsRule)) ui.findingsRule = 'all';

  const chip = (value, label, count) => `<button class="chip ${ui.findingsSeverity === value ? 'active' : ''}" type="button" data-action="findings-severity" data-severity="${value}" aria-pressed="${ui.findingsSeverity === value}">${escapeHtml(label)} <b>${count}</b></button>`;
  const chips = [
    chip('all', 'Semua', counts.total),
    ...SEVERITY_ORDER.map((severity) => chip(severity, severityLabel(severity), counts[severity] || 0)),
  ].join('');

  const ruleOptions = ['<option value="all">Semua rule</option>']
    .concat(rules.map((rule) => `<option value="${escapeHtml(rule)}" ${ui.findingsRule === rule ? 'selected' : ''}>${escapeHtml(rule)}</option>`))
    .join('');

  return `
    ${errorBanner()}
    <div class="section-head">
      <div><div class="eyebrow">Rules engine</div><h2>Findings Explorer</h2><p>Temuan dihasilkan oleh deteksi module-05 terhadap evidence sintetis dan trusted driver inventory.</p></div>
      <div class="report-actions">
        <span class="badge sev-${SCORE_TONE_CLASS[scoreTone(findings.overall_score)] || 'low'}">score ${findings.overall_score}</span>
        <span class="badge">${escapeHtml(String(findings.score_interpretation || '').replace(/_/g, ' '))}</span>
      </div>
    </div>

    <section class="panel">
      <div class="panel-body">
        <div class="toolbar">
          <div class="chip-row" role="group" aria-label="Filter severity">${chips}</div>
          <div class="toolbar-group">
            <select class="field-select" id="findingsRule" aria-label="Filter rule ID">${ruleOptions}</select>
            <input class="field-input" id="findingsSearch" type="search" placeholder="Cari judul, rule, evidence…" value="${escapeHtml(ui.findingsQuery)}" aria-label="Cari temuan">
          </div>
        </div>
        <p class="inline-note" id="findingsCount" aria-live="polite"></p>
        <div class="findings-list" id="findingsList"></div>
      </div>
      <div class="panel-foot"><span>Review indicators, bukan bukti kompromi</span><span>GET /api/findings</span></div>
    </section>
  `;
}

function filteredFindings() {
  const all = state.findings?.findings || [];
  return all.filter((finding) => {
    const severity = severityKey(finding.severity);
    if (ui.findingsSeverity !== 'all' && severity !== ui.findingsSeverity) return false;
    if (ui.findingsRule !== 'all' && finding.rule_id !== ui.findingsRule) return false;
    const haystack = [
      finding.rule_id,
      finding.title,
      finding.description,
      finding.recommendation,
      finding.related_driver || '',
      finding.related_pid ?? '',
      ...(finding.evidence || []),
    ].join(' ');
    return matchesText(haystack, ui.findingsQuery);
  });
}

function renderFindingsList() {
  const host = document.getElementById('findingsList');
  const countEl = document.getElementById('findingsCount');
  if (!host || !state.findings) return;
  const items = filteredFindings();
  if (countEl) {
    countEl.textContent = `Menampilkan ${items.length} dari ${state.findings.total_count} temuan · ${state.findings.filtered_count} dari server`;
  }
  if (!items.length) {
    host.innerHTML = '<div class="empty-state"><strong>Tidak ada temuan yang cocok.</strong>Coba ubah filter severity, rule, atau kata kunci.</div>';
    return;
  }
  host.innerHTML = items.map((finding) => {
    const key = severityKey(finding.severity);
    const confidence = confidencePercent(finding.confidence);
    const meta = [];
    if (finding.related_pid !== null && finding.related_pid !== undefined) meta.push(`<span>PID ${escapeHtml(finding.related_pid)}</span>`);
    if (finding.related_driver) meta.push(`<span>Driver ${escapeHtml(finding.related_driver)}</span>`);
    const evidence = (finding.evidence || []).map((item) => `<li>${escapeHtml(item)}</li>`).join('');
    return `<article class="finding-card sev-${key}">
      <div class="finding-head">
        <div class="finding-tags">${refreshBadge(finding.severity)}<span class="rule-id">${escapeHtml(finding.rule_id)}</span></div>
        <span class="confidence-tag">confidence ${confidence}%</span>
      </div>
      <h3 class="finding-title">${escapeHtml(finding.title)}</h3>
      <p class="finding-desc">${escapeHtml(finding.description)}</p>
      <progress class="confidence-progress" max="100" value="${confidence}" aria-label="Confidence ${confidence}%"></progress>
      ${meta.length ? `<div class="finding-meta">${meta.join('')}</div>` : ''}
      <details class="finding-details" ${key === 'critical' || key === 'high' ? 'open' : ''}>
        <summary>Evidence & rekomendasi</summary>
        ${evidence ? `<ul class="finding-evidence">${evidence}</ul>` : ''}
        <p class="finding-reco"><strong>Rekomendasi:</strong> ${escapeHtml(finding.recommendation)}</p>
      </details>
    </article>`;
  }).join('');
}

/* ---------- Processes ---------- */

function processNameByPid(pid) {
  const evidence = state.evidence;
  if (!evidence || pid === null || pid === undefined) return '—';
  const match = [...(evidence.processes || []), ...(evidence.scanned_processes || [])]
    .find((process) => Number(process.pid) === Number(pid));
  return match ? match.name : 'Tidak dikenal';
}

function renderProcessNode(node, unlinked) {
  const scanOnly = unlinked.has(Number(node.pid));
  const icon = scanOnly ? 'SCN' : 'PRC';
  const children = node.children || [];
  return `<li class="tree-node">
    <div class="tree-card ${scanOnly ? 'scan-only' : ''}">
      <span class="tree-icon" aria-hidden="true">${icon}</span>
      <div class="tree-main">
        <div class="tree-name">${escapeHtml(node.name)} ${scanOnly ? '<span class="badge sev-high">scan-only</span>' : ''}</div>
        <div class="tree-meta">PID ${escapeHtml(node.pid)} · PPID ${escapeHtml(node.ppid ?? '—')} · ${escapeHtml(node.source)}</div>
        <span class="tree-path">${escapeHtml(node.image_path || 'image path tidak tersedia')}</span>
      </div>
    </div>
    ${children.length ? `<ul class="tree-children">${children.map((child) => renderProcessNode(child, unlinked)).join('')}</ul>` : ''}
  </li>`;
}

function viewProcesses() {
  const analytics = state.analytics;
  const evidence = state.evidence;
  if (!analytics || !evidence) {
    return `${errorBanner()}<div class="empty-state"><strong>Data proses belum tersedia.</strong>Muat ulang untuk mencoba lagi.</div>`;
  }
  const unlinked = new Set((analytics.unlinked_pids || []).map(Number));
  const tree = (analytics.process_tree || []).length
    ? `<ul class="tree-list">${analytics.process_tree.map((node) => renderProcessNode(node, unlinked)).join('')}</ul>`
    : '<p class="empty-inline">Tidak ada proses pada evidence.</p>';

  const scanOnlyProcesses = (evidence.scanned_processes || []).filter((process) => unlinked.has(Number(process.pid)));
  const unlinkedPanel = scanOnlyProcesses.length
    ? `<div class="findings-list">${scanOnlyProcesses.map((process) => `
        <article class="finding-card sev-${scanOnlyProcesses.length ? 'high' : 'low'}">
          <div class="finding-head">
            <div class="finding-tags"><span class="badge sev-high">scan-only</span><span class="rule-id">PID ${escapeHtml(process.pid)}</span></div>
            <span class="confidence-tag">${escapeHtml(process.source)}</span>
          </div>
          <h3 class="finding-title">${escapeHtml(process.name)}</h3>
          <p class="finding-desc">Ditemukan di hasil scan tetapi tidak ada di daftar proses utama — kandidat review untuk discrepancy (MEM-001).</p>
        </article>`).join('')}</div>`
    : '<p class="empty-inline">Tidak ada proses scan-only. Semua PID hasil scan terhubung ke daftar proses utama.</p>';

  const connections = (evidence.network_connections || []).map((connection) => {
    const local = `${connection.local_address || '?'}:${connection.local_port ?? '*'}${connection.protocol === 'TCP' ? '' : '/' + connection.protocol}`;
    const remote = `${connection.remote_address || '?'}:${connection.remote_port ?? '*'}`;
    return `<tr>
      <td>${escapeHtml(connection.protocol)}</td>
      <td class="wrap-cell mono">${escapeHtml(local)}</td>
      <td class="wrap-cell mono">${escapeHtml(remote)}</td>
      <td><span class="badge">${escapeHtml(connection.state || 'unknown')}</span></td>
      <td class="mono">${escapeHtml(connection.pid ?? '—')}</td>
      <td>${escapeHtml(processNameByPid(connection.pid))}</td>
      <td class="muted">${escapeHtml(connection.source)}</td>
    </tr>`;
  }).join('');

  const moduleSizes = (evidence.kernel_modules || []).map((module) => ({
    name: module.name,
    count: Number(module.size) || 0,
  }));

  return `
    ${errorBanner()}
    <div class="section-head">
      <div><div class="eyebrow">Relasi proses</div><h2>Peta Proses & Koneksi</h2><p>Hierarki parent-child dari daftar proses utama, ditambah kandidat scan-only dan koneksi jaringan.</p></div>
      <div class="report-actions">
        <span class="badge sev-high">${unlinked.size} scan-only PID</span>
        <span class="badge">${escapeHtml(analytics.process_tree?.length || 0)} root proses</span>
      </div>
    </div>

    <div class="grid grid-2-1">
      <section class="panel">
        <div class="panel-head"><div><div class="panel-title">Process tree</div><div class="panel-sub">Sumber: evidence.processes · parent berdasarkan PPID</div></div></div>
        <div class="panel-body">${tree}</div>
      </section>
      <div class="stack">
        <section class="panel">
          <div class="panel-head"><div><div class="panel-title">Kandidat scan-only</div><div class="panel-sub">PID di scanned_processes tanpa pasangan di processes</div></div></div>
          <div class="panel-body">${unlinkedPanel}</div>
        </section>
        <section class="panel">
          <div class="panel-head"><div><div class="panel-title">Ukuran kernel module</div><div class="panel-sub">Total ${escapeHtml(formatBytes(analytics.kernel_module_bytes))}</div></div></div>
          <div class="panel-body">${barRows(moduleSizes, { format: formatBytes, emptyText: 'Tidak ada kernel module.' })}</div>
        </section>
        <section class="panel">
          <div class="panel-head"><div><div class="panel-title">Sumber data proses</div><div class="panel-sub">processes vs scanned_processes</div></div></div>
          <div class="panel-body">
            ${barRows(analytics.process_sources, { emptyText: 'Tidak ada data process source.' })}
            <hr>
            ${barRows(analytics.scanned_process_sources, { emptyText: 'Tidak ada data scan source.' })}
          </div>
        </section>
      </div>
    </div>

    <div class="section-head">
      <div><div class="eyebrow">Jaringan</div><h2>Koneksi tercatat</h2></div>
    </div>
    <section class="panel">
      <div class="panel-body">
        <div class="table-wrap">
          <table class="data-table">
            <thead><tr><th>Protocol</th><th>Local</th><th>Remote</th><th>State</th><th>PID</th><th>Process</th><th>Source</th></tr></thead>
            <tbody>${connections || '<tr><td colspan="7" class="muted">Tidak ada koneksi jaringan pada evidence.</td></tr>'}</tbody>
          </table>
        </div>
      </div>
      <div class="panel-foot"><span>PID dicocokkan ke daftar proses/scan</span><span>GET /api/evidence</span></div>
    </section>
  `;
}

/* ---------- Evidence ---------- */

function evidenceTabCount(tabId) {
  const evidence = state.evidence || {};
  if (tabId === 'processes') return (evidence.processes || []).length;
  if (tabId === 'scanned') return (evidence.scanned_processes || []).length;
  if (tabId === 'modules') return (evidence.kernel_modules || []).length;
  if (tabId === 'drivers') return (evidence.drivers || []).length;
  if (tabId === 'network') return (evidence.network_connections || []).length;
  return 0;
}

function evidenceDataset(tabId) {
  const evidence = state.evidence || {};
  if (tabId === 'processes' || tabId === 'scanned') {
    const source = tabId === 'processes' ? evidence.processes : evidence.scanned_processes;
    return {
      columns: ['PID', 'Nama', 'PPID', 'Image path', 'Command line', 'Source'],
      rows: (source || []).map((process) => [
        process.pid,
        process.name,
        process.ppid ?? '—',
        process.image_path || '—',
        process.command_line || '—',
        process.source,
      ]),
    };
  }
  if (tabId === 'modules') {
    return {
      columns: ['Nama', 'Base address', 'Ukuran', 'Path', 'Source'],
      rows: (evidence.kernel_modules || []).map((module) => [
        module.name,
        module.base_address || '—',
        formatBytes(module.size),
        module.path || '—',
        module.source,
      ]),
    };
  }
  if (tabId === 'drivers') {
    return {
      columns: ['Nama', 'Path', 'Signature', 'SHA-256', 'Ukuran', 'Source'],
      rows: (evidence.drivers || []).map((driver) => [
        driver.name,
        driver.path || '—',
        driver.signature_status || 'tidak tersedia',
        driver.sha256 || '—',
        formatBytes(driver.size),
        driver.source,
      ]),
    };
  }
  return {
    columns: ['Protocol', 'Local', 'Remote', 'State', 'PID', 'Process', 'Source'],
    rows: (evidence.network_connections || []).map((connection) => [
      connection.protocol,
      `${connection.local_address || '?'}:${connection.local_port ?? '*'}${connection.protocol === 'TCP' ? '' : '/' + connection.protocol}`,
      `${connection.remote_address || '?'}:${connection.remote_port ?? '*'}`,
      connection.state || '—',
      connection.pid ?? '—',
      processNameByPid(connection.pid),
      connection.source,
    ]),
  };
}

function viewEvidence() {
  if (!state.evidence) {
    return `${errorBanner()}<div class="empty-state"><strong>Data evidence belum tersedia.</strong>Muat ulang halaman untuk mencoba lagi.</div>`;
  }
  const tabs = EVIDENCE_TABS.map((tab) => `<button class="tab ${ui.evidenceTab === tab.id ? 'active' : ''}" type="button" data-action="evidence-tab" data-tab="${tab.id}" aria-pressed="${ui.evidenceTab === tab.id}">${escapeHtml(tab.label)} <span>${evidenceTabCount(tab.id)}</span></button>`).join('');
  return `
    ${errorBanner()}
    <div class="section-head">
      <div><div class="eyebrow">Raw snapshot</div><h2>Evidence Explorer</h2><p>Jelajahi record mentah dari fixture evidence sintetis. Semua nilai di-escape sebelum dirender.</p></div>
      <span class="badge">read-only</span>
    </div>
    <section class="panel">
      <div class="panel-body">
        <div class="tabs" role="group" aria-label="Kategori evidence">${tabs}</div>
        <div class="toolbar">
          <input class="field-input" id="evidenceSearch" type="search" placeholder="Filter baris berdasarkan teks…" value="${escapeHtml(ui.evidenceQuery)}" aria-label="Filter evidence">
          <span class="inline-note" id="evidenceCount" aria-live="polite"></span>
        </div>
        <div id="evidenceTable"></div>
      </div>
      <div class="panel-foot"><span>Data berasal dari GET /api/evidence</span><span>Synthetic training evidence</span></div>
    </section>
  `;
}

function renderEvidenceTable() {
  const host = document.getElementById('evidenceTable');
  const countEl = document.getElementById('evidenceCount');
  if (!host) return;
  const { columns, rows } = evidenceDataset(ui.evidenceTab);
  const filtered = rows.filter((row) => matchesText(row.join(' '), ui.evidenceQuery));
  if (countEl) countEl.textContent = `${filtered.length} / ${rows.length} baris`;
  const head = columns.map((column) => `<th scope="col">${escapeHtml(column)}</th>`).join('');
  const body = filtered.length
    ? filtered.map((row) => `<tr>${row.map((cell) => `<td class="wrap-cell">${escapeHtml(cell)}</td>`).join('')}</tr>`).join('')
    : `<tr><td colspan="${columns.length}" class="muted">Tidak ada baris yang cocok dengan filter.</td></tr>`;
  host.innerHTML = `<div class="table-wrap"><table class="data-table"><thead><tr>${head}</tr></thead><tbody>${body}</tbody></table></div>`;
}

/* ---------- IOCTL Lab ---------- */

function viewIoctl() {
  return `
    ${errorBanner()}
    <div class="section-head">
      <div><div class="eyebrow">Static decoder</div><h2>IOCTL Design Lab</h2><p>Dekode field CTL_CODE dan jalankan heuristik desain statis. Tidak ada request yang dikirim ke device apa pun.</p></div>
      <span class="badge">GET /api/ioctl/decode</span>
    </div>
    <div class="ioctl-layout">
      <section class="panel">
        <div class="panel-head"><div><div class="panel-title">Decode kode IOCTL</div><div class="panel-sub">Masukkan angka desimal 32-bit atau heksadesimal 0x…</div></div></div>
        <div class="panel-body">
          <form class="ioctl-form" id="ioctlForm" autocomplete="off">
            <input class="code-input" id="ioctlInput" name="code" type="text" inputmode="decimal" spellcheck="false" placeholder="contoh: 0x222004" value="${escapeHtml(state.ioctl.input)}" aria-label="Kode IOCTL">
            <button class="btn btn-primary" type="submit" id="ioctlSubmit">Decode</button>
          </form>
          <div class="example-row">
            <span>Contoh cepat:</span>
            ${IOCTL_EXAMPLES.map((code) => `<button class="code-chip" type="button" data-action="ioctl-example" data-code="${escapeHtml(code)}">${escapeHtml(code)}</button>`).join('')}
          </div>
          <div id="ioctlResult" aria-live="polite"></div>
          <p class="disclaimer">Decoder hanya melakukan dekonstruksi field CTL_CODE dan pemeriksaan heuristik. Temuan bersifat indikator review, bukan bukti kerentanan.</p>
        </div>
      </section>
      <div class="stack">
        <section class="panel">
          <div class="panel-head"><div><div class="panel-title">Riwayat dekode</div><div class="panel-sub">Disimpan lokal di browser (maks. 8)</div></div><button class="btn btn-sm" type="button" data-action="ioctl-clear-history">Bersihkan</button></div>
          <div class="panel-body"><div class="history-list" id="ioctlHistory"></div></div>
        </section>
        <section class="panel">
          <div class="panel-head"><div><div class="panel-title">Cara membaca field</div></div></div>
          <div class="panel-body">
            <dl class="meta-grid">
              <div><dt>Device type</dt><dd>Jenis device yang dituju (16-bit).</dd></div>
              <div><dt>Function</dt><dd>Nomor fungsi di dalam device tersebut.</dd></div>
              <div><dt>Method</dt><dd>Cara buffer dikirim: buffered, direct, atau neither.</dd></div>
              <div><dt>Access</dt><dd>Hak akses buffer: read, write, atau any.</dd></div>
            </dl>
          </div>
        </section>
      </div>
    </div>
  `;
}

function renderIoctlResult() {
  const host = document.getElementById('ioctlResult');
  if (!host) return;
  const ioctl = state.ioctl;
  if (ioctl.loading) {
    host.innerHTML = '<div class="result-card"><div class="loading-panel"><span class="spinner" aria-hidden="true"></span><p>Mendekode kode IOCTL…</p></div></div>';
    return;
  }
  if (ioctl.error) {
    host.innerHTML = `<div class="alert" role="alert">${escapeHtml(ioctl.error)}</div>`;
    return;
  }
  const result = ioctl.result;
  if (!result) {
    host.innerHTML = '<div class="result-card"><div class="empty-state"><strong>Belum ada kode yang didekode</strong>Pilih contoh cepat atau masukkan kode IOCTL 32-bit.</div></div>';
    return;
  }
  const fields = [
    ['Raw', result.raw],
    ['Device type', result.device_type],
    ['Function', result.function],
    ['Access', result.access],
    ['Method', result.method],
  ].map(([label, value]) => `<div class="result-field"><span class="result-label">${escapeHtml(label)}</span><span class="result-value">${escapeHtml(value)}</span></div>`).join('');

  const findings = (result.findings || []).length
    ? result.findings.map((finding) => `<div class="finding-mini">
        <div class="finding-mini-head">${refreshBadge(finding.severity)}<span class="rule-id">${escapeHtml(finding.rule_id)}</span><span>${escapeHtml(finding.title)}</span></div>
        <p>${escapeHtml(finding.recommendation)}</p>
      </div>`).join('')
    : '<p class="inline-note">Tidak ada indikator desain yang ditandai untuk kode ini.</p>';

  host.innerHTML = `<div class="result-card">
    <div class="result-top">
      <span class="result-code">${escapeHtml(result.raw)}</span>
      <span class="badge ${(result.findings || []).length ? 'sev-medium' : 'status-ready'}">${(result.findings || []).length} indikator</span>
    </div>
    <div class="result-grid">${fields}</div>
    <div class="result-findings">${findings}</div>
    <p class="disclaimer">${escapeHtml(result.disclaimer)}</p>
  </div>`;
}

function renderIoctlHistory() {
  const host = document.getElementById('ioctlHistory');
  if (!host) return;
  const history = state.ioctl.history;
  host.innerHTML = history.length
    ? history.map((code) => `<button class="code-chip" type="button" data-action="ioctl-example" data-code="${escapeHtml(code)}">${escapeHtml(code)}</button>`).join('')
    : '<p class="inline-note">Riwayat masih kosong. Kode yang berhasil didekode akan muncul di sini.</p>';
}

function pushHistory(code) {
  state.ioctl.history = [code, ...state.ioctl.history.filter((item) => item.toLowerCase() !== code.toLowerCase())].slice(0, 8);
  saveHistory();
}

async function decodeIoctl(rawInput) {
  const raw = String(rawInput ?? '').trim();
  state.ioctl.input = raw;
  if (!validateIoctlInput(raw)) {
    state.ioctl.loading = false;
    state.ioctl.result = null;
    state.ioctl.error = 'Format tidak valid. Gunakan bilangan desimal 32-bit atau heksadesimal 0x… (maksimal 8 digit hex).';
    renderIoctlResult();
    return;
  }
  state.ioctl.loading = true;
  state.ioctl.error = null;
  renderIoctlResult();
  try {
    const result = await apiGet(`/api/ioctl/decode?code=${encodeURIComponent(raw)}`);
    state.ioctl.result = result;
    state.ioctl.error = null;
    pushHistory(raw);
    recordActivity('IOCTL didekode', `${result.raw} · ${result.method} / ${result.access}`);
  } catch (error) {
    state.ioctl.result = null;
    state.ioctl.error = error?.message || 'Gagal mendekode kode IOCTL.';
  } finally {
    state.ioctl.loading = false;
    renderIoctlResult();
    renderIoctlHistory();
  }
}

/* ---------- Report ---------- */

function viewReport() {
  if (!state.report) {
    return `${errorBanner()}<div class="empty-state"><strong>Laporan belum tersedia.</strong>Muat ulang halaman untuk mencoba lagi.</div>`;
  }
  const report = state.report;
  const summary = report.evidence_summary || {};
  const pills = [
    ['Processes', summary.process_count ?? 0],
    ['Scanned', summary.scanned_process_count ?? 0],
    ['Kernel modules', summary.kernel_module_count ?? 0],
    ['Drivers', summary.driver_count ?? 0],
    ['Connections', summary.network_connection_count ?? 0],
    ['Findings', summary.finding_count ?? 0],
    ['Risk score', report.overall_score ?? 0],
  ].map(([label, value]) => `<div class="summary-pill">${escapeHtml(label)}<b>${escapeHtml(value)}</b></div>`).join('');

  const findings = (report.findings || []).map((finding) => `
    <article class="finding-card sev-${severityKey(finding.severity)}">
      <div class="finding-head">
        <div class="finding-tags">${refreshBadge(finding.severity)}<span class="rule-id">${escapeHtml(finding.rule_id)}</span></div>
        <span class="confidence-tag">confidence ${confidencePercent(finding.confidence)}%</span>
      </div>
      <h3 class="finding-title">${escapeHtml(finding.title)}</h3>
      <p class="finding-desc">${escapeHtml(finding.description)}</p>
    </article>`).join('');

  return `
    ${errorBanner()}
    <div class="section-head">
      <div><div class="eyebrow">Export</div><h2>Laporan Analisis</h2><p>Ringkasan laporan dibuat oleh report builder module-05 dan disajikan read-only oleh backend.</p></div>
      <div class="report-actions">
        <button class="btn" type="button" data-action="download-json">Unduh JSON</button>
        <button class="btn" type="button" data-action="download-markdown">Unduh Markdown</button>
        <button class="btn btn-primary" type="button" data-action="copy-markdown">Salin Markdown</button>
      </div>
    </div>

    <div class="grid grid-2-1">
      <div class="stack">
        <section class="panel">
          <div class="panel-head"><div><div class="panel-title">${escapeHtml(report.case_id || 'Case')}</div><div class="panel-sub">Dibuat ${escapeHtml(formatDateTime(report.generated_at))} · tool v${escapeHtml(report.tool_version || '—')}</div></div><span class="badge sev-${SCORE_TONE_CLASS[scoreTone(report.overall_score)] || 'low'}">${escapeHtml(String(report.score_interpretation || '').replace(/_/g, ' '))}</span></div>
          <div class="panel-body">
            <div class="summary-strip">${pills}</div>
          </div>
          <div class="panel-foot"><span>GET /api/report</span><span>Score ${escapeHtml(report.overall_score)}</span></div>
        </section>
        <section class="panel">
          <div class="panel-head"><div><div class="panel-title">Ringkasan temuan</div><div class="panel-sub">${(report.findings || []).length} temuan</div></div></div>
          <div class="panel-body"><div class="findings-list">${findings || '<div class="empty-state">Tidak ada temuan pada laporan ini.</div>'}</div></div>
        </section>
      </div>
      <section class="panel">
        <div class="panel-head"><div><div class="panel-title">Pratinjau Markdown</div><div class="panel-sub">GET /api/report?format=markdown</div></div><button class="btn btn-sm" type="button" data-action="refresh-report">Muat ulang</button></div>
        <div class="panel-body"><pre class="markdown-preview" id="reportMarkdown" tabindex="0">Memuat laporan Markdown…</pre></div>
      </section>
    </div>
  `;
}

async function loadReportMarkdown(force = false) {
  if (!force && state.reportMarkdown) {
    renderReportMarkdown();
    return;
  }
  state.reportMarkdown = null;
  state.reportMarkdownError = null;
  renderReportMarkdown();
  try {
    const response = await fetch('/api/report?format=markdown', {
      method: 'GET',
      headers: { Accept: 'text/markdown' },
      cache: 'no-store',
    });
    if (!response.ok) throw new Error(`HTTP ${response.status}`);
    state.reportMarkdown = await response.text();
  } catch (error) {
    state.reportMarkdownError = error?.message || 'gagal memuat';
  }
  renderReportMarkdown();
}

function renderReportMarkdown() {
  const el = document.getElementById('reportMarkdown');
  if (!el) return;
  if (state.reportMarkdown) el.textContent = state.reportMarkdown;
  else if (state.reportMarkdownError) el.textContent = `Gagal memuat pratinjau Markdown: ${state.reportMarkdownError}`;
  else el.textContent = 'Memuat laporan Markdown…';
}

function downloadFile(filename, content, mimeType) {
  const blob = new Blob([content], { type: mimeType });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = filename;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  window.setTimeout(() => URL.revokeObjectURL(url), 1000);
}

function downloadJsonReport() {
  if (!state.report) {
    showToast('Laporan JSON belum tersedia.', 'warn');
    return;
  }
  const filename = buildReportFilename(state.report.case_id, 'json');
  downloadFile(filename, JSON.stringify(state.report, null, 2), 'application/json');
  recordActivity('Laporan diunduh', filename);
  showToast(`Mengunduh ${filename}`, 'success');
}

async function downloadMarkdownReport() {
  if (!state.reportMarkdown) await loadReportMarkdown();
  if (!state.reportMarkdown) {
    showToast('Laporan Markdown belum tersedia.', 'warn');
    return;
  }
  const filename = buildReportFilename(state.report?.case_id, 'md');
  downloadFile(filename, state.reportMarkdown, 'text/markdown');
  recordActivity('Laporan diunduh', filename);
  showToast(`Mengunduh ${filename}`, 'success');
}

async function copyMarkdownReport() {
  if (!state.reportMarkdown) await loadReportMarkdown();
  if (!state.reportMarkdown) {
    showToast('Laporan Markdown belum tersedia.', 'warn');
    return;
  }
  try {
    await navigator.clipboard.writeText(state.reportMarkdown);
    showToast('Markdown laporan disalin ke clipboard.', 'success');
  } catch {
    showToast('Clipboard tidak tersedia di browser ini.', 'warn');
  }
}

/* ---------- Global search ---------- */

function openSearch() {
  if (!searchOverlay) return;
  state.search.open = true;
  searchOverlay.hidden = false;
  document.body.classList.add('search-open');
  if (searchInput) {
    searchInput.focus();
    searchInput.select();
  }
  renderSearchResults();
}

function closeSearch() {
  if (!searchOverlay) return;
  state.search.open = false;
  searchOverlay.hidden = true;
  document.body.classList.remove('search-open');
}

function handleSearchInput(value) {
  state.search.query = value;
  const query = value.trim();
  window.clearTimeout(state.search.timer);
  const requestId = ++state.search.requestId;
  if (query.length < 2) {
    state.search.loading = false;
    state.search.response = null;
    state.search.error = null;
    renderSearchResults();
    return;
  }
  state.search.loading = true;
  state.search.error = null;
  renderSearchResults();
  state.search.timer = window.setTimeout(async () => {
    try {
      const response = await apiGet(`/api/search?q=${encodeURIComponent(query)}`);
      if (requestId !== state.search.requestId) return;
      state.search.response = response;
      state.search.error = null;
    } catch (error) {
      if (requestId !== state.search.requestId) return;
      state.search.response = null;
      state.search.error = error?.message || 'Pencarian gagal.';
    }
    state.search.loading = false;
    renderSearchResults();
  }, 180);
}

function renderSearchResults() {
  const host = document.getElementById('searchResults');
  if (!host) return;
  const search = state.search;
  if (search.loading) {
    host.innerHTML = '<div class="search-hint">Mencari di seluruh evidence…</div>';
    return;
  }
  if (search.error) {
    host.innerHTML = `<div class="search-hint">${escapeHtml(search.error)}</div>`;
    return;
  }
  if (!search.response) {
    host.innerHTML = '<div class="search-hint">Ketik minimal 2 karakter. Coba “training”, “driver”, “unsigned”, “2400”, atau “IOCTL”.</div>';
    return;
  }
  const response = search.response;
  if (!response.total) {
    host.innerHTML = `<div class="search-hint">Tidak ada hasil untuk “${escapeHtml(response.query)}”.</div>`;
    return;
  }
  const groups = SEARCH_KINDS.map((kind) => {
    const hits = response.hits.filter((hit) => hit.kind === kind);
    if (!hits.length) return '';
    return `<section class="search-group">
      <div class="search-group-title">${escapeHtml(SEARCH_KIND_LABELS[kind] || kind)} · ${hits.length}</div>
      ${hits.map((hit) => `<button class="search-hit" type="button" data-action="search-hit" data-kind="${escapeHtml(hit.kind)}">
        <span class="hit-title">${escapeHtml(hit.title)}</span>
        <span class="hit-subtitle">${escapeHtml(hit.subtitle)}</span>
        ${(hit.fields || []).length ? `<span class="hit-fields">${hit.fields.map((field) => `<span class="hit-field">${escapeHtml(field)}</span>`).join('')}</span>` : ''}
      </button>`).join('')}
    </section>`;
  }).join('');
  host.innerHTML = `${groups}${response.truncated ? `<div class="search-hint">Menampilkan ${escapeHtml(response.returned)} dari ${escapeHtml(response.total)} hasil. Persempit kata kunci untuk melihat lebih spesifik.</div>` : ''}`;
}

/* ---------- Render pipeline ---------- */

function routeView(route) {
  if (route === 'findings') return viewFindings();
  if (route === 'processes') return viewProcesses();
  if (route === 'evidence') return viewEvidence();
  if (route === 'ioctl') return viewIoctl();
  if (route === 'report') return viewReport();
  return viewOverview();
}

function syncView() {
  if (state.route === 'findings') renderFindingsList();
  if (state.route === 'evidence') renderEvidenceTable();
  if (state.route === 'ioctl') {
    renderIoctlResult();
    renderIoctlHistory();
  }
  if (state.route === 'report') renderReportMarkdown();
}

function render() {
  state.route = currentRoute();
  updateChrome();
  if (state.connection === 'loading' && !state.overview && !state.evidence) {
    viewEl.innerHTML = '<div class="loading-panel"><span class="spinner" aria-hidden="true"></span><p>Memuat data dari lab-backend lokal…</p></div>';
    return;
  }
  viewEl.innerHTML = routeView(state.route);
  syncView();
}

/* ---------- Events ---------- */

function navigate(hash) {
  if (window.location.hash === hash) {
    render();
    window.scrollTo(0, 0);
  } else {
    window.location.hash = hash;
  }
}

async function handleAction(actionEl) {
  const action = actionEl.dataset.action;
  if (action === 'open-search') {
    openSearch();
  } else if (action === 'close-search') {
    closeSearch();
  } else if (action === 'theme') {
    toggleTheme();
  } else if (action === 'refresh') {
    await loadAll({ announce: true });
  } else if (action === 'retry') {
    await loadAll({ announce: true });
  } else if (action === 'findings-severity') {
    ui.findingsSeverity = actionEl.dataset.severity || 'all';
    document.querySelectorAll('[data-action="findings-severity"]').forEach((button) => {
      const active = button.dataset.severity === ui.findingsSeverity;
      button.classList.toggle('active', active);
      button.setAttribute('aria-pressed', String(active));
    });
    renderFindingsList();
  } else if (action === 'evidence-tab') {
    ui.evidenceTab = actionEl.dataset.tab || 'processes';
    document.querySelectorAll('[data-action="evidence-tab"]').forEach((button) => {
      const active = button.dataset.tab === ui.evidenceTab;
      button.classList.toggle('active', active);
      button.setAttribute('aria-pressed', String(active));
    });
    renderEvidenceTable();
  } else if (action === 'ioctl-example') {
    const code = actionEl.dataset.code || '';
    const input = document.getElementById('ioctlInput');
    if (input) input.value = code;
    state.ioctl.input = code;
    await decodeIoctl(code);
  } else if (action === 'ioctl-clear-history') {
    state.ioctl.history = [];
    saveHistory();
    renderIoctlHistory();
    showToast('Riwayat dekode dibersihkan.', 'success');
  } else if (action === 'download-json') {
    downloadJsonReport();
  } else if (action === 'download-markdown') {
    await downloadMarkdownReport();
  } else if (action === 'copy-markdown') {
    await copyMarkdownReport();
  } else if (action === 'refresh-report') {
    await loadReportMarkdown(true);
    showToast('Pratinjau Markdown dimuat ulang.', 'success');
  } else if (action === 'search-hit') {
    const kind = actionEl.dataset.kind;
    closeSearch();
    if (kind === 'driver') {
      ui.evidenceTab = 'drivers';
      navigate('#/evidence');
    } else if (kind === 'module') {
      navigate('#/overview');
    } else if (kind === 'process' || kind === 'scanned_process' || kind === 'kernel_module' || kind === 'network') {
      navigate('#/processes');
    } else {
      navigate('#/evidence');
    }
  }
}

function bindEvents() {
  document.addEventListener('click', (event) => {
    if (event.target === searchOverlay) {
      closeSearch();
      return;
    }
    const actionEl = event.target.closest('[data-action]');
    if (actionEl) {
      handleAction(actionEl).catch((error) => showToast(error?.message || 'Terjadi kesalahan.', 'error'));
      return;
    }
    if (event.target.closest('.nav-link')) document.body.classList.remove('sidebar-open');
  });

  document.addEventListener('input', (event) => {
    const el = event.target;
    if (el.id === 'findingsSearch') {
      ui.findingsQuery = el.value;
      renderFindingsList();
    } else if (el.id === 'evidenceSearch') {
      ui.evidenceQuery = el.value;
      renderEvidenceTable();
    } else if (el.id === 'searchInput') {
      handleSearchInput(el.value);
    } else if (el.id === 'ioctlInput') {
      state.ioctl.input = el.value;
    }
  });

  document.addEventListener('change', (event) => {
    const el = event.target;
    if (el.id === 'findingsRule') {
      ui.findingsRule = el.value;
      renderFindingsList();
    }
  });

  document.addEventListener('submit', (event) => {
    if (event.target.id !== 'ioctlForm') return;
    event.preventDefault();
    const input = document.getElementById('ioctlInput');
    decodeIoctl(input ? input.value : state.ioctl.input);
  });

  document.addEventListener('keydown', (event) => {
    const key = event.key.toLowerCase();
    if ((event.ctrlKey || event.metaKey) && key === 'k') {
      event.preventDefault();
      if (state.search.open) closeSearch();
      else openSearch();
      return;
    }
    if (event.key === 'Escape') {
      if (state.search.open) closeSearch();
      else document.body.classList.remove('sidebar-open');
      return;
    }
    if (event.key === 'Enter' && state.search.open && document.activeElement === searchInput) {
      const first = document.querySelector('#searchResults [data-action="search-hit"]');
      if (first) {
        event.preventDefault();
        first.click();
      }
    }
  });

  const menuBtn = document.getElementById('menuBtn');
  const scrim = document.getElementById('sidebarScrim');
  if (menuBtn) {
    menuBtn.addEventListener('click', () => {
      const open = document.body.classList.toggle('sidebar-open');
      menuBtn.setAttribute('aria-expanded', String(open));
    });
  }
  if (scrim) scrim.addEventListener('click', () => document.body.classList.remove('sidebar-open'));

  window.addEventListener('hashchange', () => {
    closeSearch();
    render();
    window.scrollTo(0, 0);
    if (state.route === 'report') loadReportMarkdown();
    const main = document.getElementById('view');
    if (main) main.focus({ preventScroll: true });
  });
}

function init() {
  initTheme();
  updateClock();
  window.setInterval(updateClock, 1000);
  bindEvents();
  state.route = currentRoute();
  loadAll().catch((error) => {
    state.connection = 'offline';
    state.errors = [error?.message || 'Gagal memuat data.'];
    render();
  });
}

if (document.readyState === 'loading') {
  document.addEventListener('DOMContentLoaded', init);
} else {
  init();
}
