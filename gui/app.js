'use strict';

const $ = (id) => document.getElementById(id);
const state = { modules: [], history: [], activity: [], lastHealth: null, evidence: null, loading: false };
const STORAGE_KEY = 'kernellab.ioctl.history.v1';

function escapeHtml(value) {
  return String(value ?? '').replace(/[&<>"']/g, (char) => ({
    '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'
  })[char]);
}

function toast(message, type = 'success') {
  const el = $('toast');
  el.textContent = message;
  el.dataset.type = type;
  el.classList.add('show');
  window.clearTimeout(toast.timer);
  toast.timer = window.setTimeout(() => el.classList.remove('show'), 2800);
}

async function api(path) {
  const response = await fetch(path, {
    method: 'GET',
    headers: { Accept: 'application/json' },
    cache: 'no-store'
  });
  const contentType = response.headers.get('content-type') || '';
  if (!contentType.includes('application/json')) {
    throw new Error(`Unexpected response from ${path}`);
  }
  const data = await response.json();
  if (!response.ok) throw new Error(data.error || `HTTP ${response.status}`);
  return data;
}

function setApiStatus(online, label) {
  $('apiIndicator').classList.toggle('online', online);
  $('apiIndicator').classList.toggle('offline', !online);
  $('lastUpdated').textContent = label;
}

function addActivity(title, detail, tone = 'green') {
  const entry = { title, detail, tone, time: new Date() };
  state.activity.unshift(entry);
  state.activity = state.activity.slice(0, 12);
  renderActivity();
}

function renderActivity() {
  const host = $('activityList');
  if (!state.activity.length) {
    host.innerHTML = '<div class="empty-state">No activity recorded in this session.</div>';
    return;
  }
  host.innerHTML = state.activity.map((entry) => `
    <div class="activity-item">
      <span class="activity-marker ${entry.tone}-marker"></span>
      <div><strong>${escapeHtml(entry.title)}</strong><small>${escapeHtml(entry.detail)}</small></div>
      <time>${entry.time.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' })}</time>
    </div>`).join('');
}

function normalizeStatus(status) {
  const value = String(status || '').toLowerCase();
  if (value.includes('ready') || value.includes('complete') || value.includes('active')) return 'ready';
  if (value.includes('review') || value.includes('warning')) return 'review';
  return 'planned';
}

function renderModules(items = state.modules) {
  $('moduleList').setAttribute('aria-busy', 'false');
  const query = $('moduleSearch').value.trim().toLowerCase();
  const filter = $('moduleFilter').value;
  const filtered = items.filter((module) => {
    const searchable = `${module.id} ${module.name} ${module.kind} ${module.description}`.toLowerCase();
    return (!query || searchable.includes(query)) && (filter === 'all' || normalizeStatus(module.status) === filter);
  });
  $('moduleCount').textContent = `${filtered.length} / ${items.length} MODULES`;
  if (!filtered.length) {
    $('moduleList').innerHTML = '<div class="empty-state">No modules match this search. Try another keyword or status.</div>';
    return;
  }
  $('moduleList').innerHTML = filtered.map((module) => {
    const status = normalizeStatus(module.status);
    return `<div class="module-row">
      <span class="module-id">${escapeHtml(module.id)}</span>
      <div class="module-info"><strong>${escapeHtml(module.name)}</strong><small>${escapeHtml(module.kind)} · ${escapeHtml(module.description)}</small></div>
      <span class="module-status ${status}"><i></i>${escapeHtml(String(module.status || status).toUpperCase())}</span>
    </div>`;
  }).join('');
}

function renderEvidence(evidence) {
  state.evidence = evidence;
  const metadata = evidence.metadata || {};
  const drivers = Array.isArray(evidence.drivers) ? evidence.drivers : [];
  const processes = Array.isArray(evidence.processes) ? evidence.processes : [];

  $('driverRows').innerHTML = drivers.length ? drivers.map((driver) => `
    <tr>
      <td>${escapeHtml(driver.name || 'Unnamed record')}</td>
      <td class="wrap-cell">${escapeHtml(driver.path || 'Not supplied')}</td>
      <td>${escapeHtml(driver.source || 'Not supplied')}</td>
    </tr>`).join('') : '<tr><td colspan="3">No driver records in this fixture.</td></tr>';

  $('integrityRows').innerHTML = drivers.length ? drivers.map((driver) => `
    <tr>
      <td>${escapeHtml(driver.name || 'Unnamed record')}</td>
      <td class="wrap-cell">${escapeHtml(driver.sha256 || 'Not supplied')}</td>
      <td>${escapeHtml(driver.signature_status || 'Not supplied')}</td>
      <td>Not supplied</td>
    </tr>`).join('') : '<tr><td colspan="4">No integrity metadata in this fixture.</td></tr>';

  $('processRows').innerHTML = processes.length ? processes.map((process) => `
    <tr>
      <td>${escapeHtml(process.pid)}</td>
      <td>${escapeHtml(process.name || 'Unnamed process')}</td>
      <td class="wrap-cell">${escapeHtml(process.image_path || 'Not supplied')}</td>
      <td>${escapeHtml(process.source || 'Not supplied')}</td>
      <td>${escapeHtml(process.create_time || 'Not provided')}</td>
    </tr>`).join('') : '<tr><td colspan="5">No process records in this fixture.</td></tr>';

  $('evidenceMeta').innerHTML = `
    <span><b>Source</b> ${escapeHtml(metadata.source_file || 'Not supplied')}</span>
    <span><b>Acquisition time</b> ${escapeHtml(metadata.acquisition_time || 'Not provided')}</span>
    <span><b>Tool</b> ${escapeHtml(metadata.analysis_tool || 'Not supplied')} ${escapeHtml(metadata.analysis_version || '')}</span>`;
  $('exportEvidenceBtn').disabled = false;
}

async function loadDashboard({ quiet = false } = {}) {
  if (state.loading) return;
  state.loading = true;
  $('refreshBtn').classList.add('is-loading');
  try {
    const [health, overview, moduleData, evidence] = await Promise.all([
      api('/api/health'), api('/api/overview'), api('/api/modules'), api('/api/evidence')
    ]);
    state.lastHealth = health;
    state.modules = Array.isArray(moduleData) ? moduleData : (moduleData.modules || []);
    $('hostStatus').classList.remove('offline', 'pending');
    $('hostName').textContent = overview.host ?? 'Local research host';
    $('osName').textContent = overview.os ?? 'Synthetic environment';
    $('driverCount').textContent = overview.driver_count ?? '—';
    $('missingCount').textContent = overview.missing_driver_images ?? '—';
    $('processCount').textContent = overview.process_count ?? '—';
    $('kernelCount').textContent = overview.kernel_module_count ?? '—';
    $('scannedCount').textContent = overview.scanned_process_count ?? '—';
    $('networkCount').textContent = overview.network_connection_count ?? '—';
    $('caseId').textContent = `CASE ${overview.evidence_case ?? 'N/A'}`;
    renderModules();
    renderEvidence(evidence);
    setApiStatus(true, `API ${String(health.status || 'ONLINE').toUpperCase()} · ${new Date().toLocaleTimeString()}`);
    if (!quiet) {
      addActivity('Dashboard data refreshed', `${state.modules.length} module records loaded from local API.`, 'green');
      toast('Dashboard berhasil diperbarui.');
    }
  } catch (error) {
    setApiStatus(false, 'Backend unavailable');
    $('hostStatus').classList.remove('pending');
    $('hostStatus').classList.add('offline');
    $('hostName').textContent = 'Start lab-backend first';
    $('osName').textContent = 'Cannot reach 127.0.0.1:8787';
    $('moduleList').setAttribute('aria-busy', 'false');
    if (!state.modules.length) {
      $('moduleList').innerHTML = '<div class="empty-state">The local backend is unavailable. Start it, then retry.<br><button type="button" class="text-button" id="moduleRetryBtn">Retry connection</button></div>';
      $('moduleRetryBtn').addEventListener('click', () => loadDashboard());
    }
    if (!quiet) toast(error.message, 'error');
    addActivity('Backend connection failed', error.message, 'amber');
  } finally {
    state.loading = false;
    $('refreshBtn').classList.remove('is-loading');
  }
}

function exportEvidenceReport() {
  if (!state.evidence) {
    toast('Evidence fixture is not available.', 'error');
    return;
  }
  try {
    const report = {
      generated_at: new Date().toISOString(),
      application_version: state.lastHealth?.version || 'unknown',
      data_source: 'synthetic',
      demo: true,
      case_id: state.evidence.metadata?.case_id || 'unknown',
      evidence: state.evidence
    };
    const caseId = String(report.case_id).replace(/[^a-zA-Z0-9._-]/g, '_') || 'fixture';
    const objectUrl = URL.createObjectURL(new Blob([JSON.stringify(report, null, 2)], {
      type: 'application/json'
    }));
    const link = document.createElement('a');
    link.href = objectUrl;
    link.download = `kernellab-${caseId}-synthetic-report.json`;
    document.body.appendChild(link);
    link.click();
    link.remove();
    window.setTimeout(() => URL.revokeObjectURL(objectUrl), 0);
    addActivity('Synthetic evidence report exported', `Case ${caseId}; data source: synthetic.`, 'cyan');
    toast('Synthetic JSON report exported.');
  } catch (error) {
    toast(`Report export failed: ${error.message}`, 'error');
  }
}

function renderDecode(result) {
  const findings = Array.isArray(result.findings) ? result.findings : [];
  const findingMarkup = findings.length ? findings.map((finding) => {
    const severity = String(finding.severity || '').toLowerCase();
    const severityClass = ['critical', 'high', 'medium', 'low', 'informational'].includes(severity)
      ? severity
      : 'informational';
    return `
    <div class="finding ${severityClass}">
      <strong>${escapeHtml(finding.severity)} · ${escapeHtml(finding.rule_id)}</strong>
      <span>${escapeHtml(finding.title)}</span>
      <small>${escapeHtml(finding.recommendation)}</small>
    </div>`;
  }).join('') : '<div class="no-findings"><span>✓</span> No design-review heuristic triggered for this value.</div>';
  $('ioctlResult').classList.remove('empty');
  $('ioctlResult').innerHTML = `
    <div class="decode-title"><strong>Decode completed</strong><span class="decode-pill">STATIC ANALYSIS</span></div>
    <div class="decode-grid">
      <div><small>RAW CODE</small><b>${escapeHtml(result.raw)}</b></div>
      <div><small>DEVICE TYPE</small><b>${escapeHtml(result.device_type)}</b></div>
      <div><small>FUNCTION</small><b>${escapeHtml(result.function)}</b></div>
      <div><small>ACCESS</small><b>${escapeHtml(result.access)}</b></div>
      <div><small>TRANSFER METHOD</small><b>${escapeHtml(result.method)}</b></div>
      <div><small>FINDINGS</small><b>${findings.length}</b></div>
    </div>
    <div class="finding-list">${findingMarkup}</div>
    <p class="disclaimer">${escapeHtml(result.disclaimer || 'Interpretation is informational. Review driver source and Microsoft documentation before making design decisions.')}</p>`;
}

function loadHistory() {
  try {
    const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) || '[]');
    state.history = Array.isArray(saved) ? saved.slice(0, 6) : [];
  } catch { state.history = []; }
  renderHistory();
}

function saveHistory() {
  try { localStorage.setItem(STORAGE_KEY, JSON.stringify(state.history.slice(0, 6))); }
  catch { /* Local storage may be disabled; the current session still works. */ }
}

function renderHistory() {
  const host = $('decodeHistory');
  if (!state.history.length) {
    host.innerHTML = '<span class="muted">No local history yet.</span>';
    return;
  }
  host.innerHTML = state.history.map((item) => `
    <button class="history-item" data-history-code="${escapeHtml(item.code)}" title="Decode ${escapeHtml(item.code)} again">
      <span>${escapeHtml(item.code)}</span><small>${escapeHtml(item.summary)}</small><i>↗</i>
    </button>`).join('');
}

async function decodeIoctl() {
  const raw = $('ioctlInput').value.trim();
  if (!raw) { toast('Masukkan IOCTL code terlebih dahulu.', 'error'); $('ioctlInput').focus(); return; }
  const button = $('decodeBtn');
  button.disabled = true;
  button.textContent = 'Decoding…';
  $('ioctlResult').classList.add('empty');
  $('ioctlResult').textContent = 'Analyzing code with the local read-only decoder…';
  try {
    const result = await api(`/api/ioctl/decode?code=${encodeURIComponent(raw)}`);
    renderDecode(result);
    const canonical = String(result.raw || raw);
    const summary = `${result.method || 'Decoded'} · ${result.findings?.length || 0} finding(s)`;
    state.history = [{ code: canonical, summary }, ...state.history.filter((item) => item.code !== canonical)].slice(0, 6);
    saveHistory();
    renderHistory();
    addActivity('IOCTL code decoded', `${canonical} · ${summary}`, 'cyan');
    toast('IOCTL berhasil dianalisis.');
  } catch (error) {
    $('ioctlResult').textContent = error.message;
    toast(error.message, 'error');
    addActivity('IOCTL decode failed', error.message, 'amber');
  } finally {
    button.disabled = false;
    button.innerHTML = 'Decode <span>→</span>';
  }
}

function updateClock() {
  $('liveClock').textContent = new Date().toLocaleTimeString([], { hour12: false });
}

function setupNavigation() {
  const links = [...document.querySelectorAll('[data-nav]')];
  const sections = links.map((link) => $(link.dataset.nav)).filter(Boolean);
  const observer = new IntersectionObserver((entries) => {
    const visible = entries.filter((entry) => entry.isIntersecting).sort((a, b) => b.intersectionRatio - a.intersectionRatio)[0];
    if (!visible) return;
    links.forEach((link) => {
      const active = link.dataset.nav === visible.target.id;
      link.classList.toggle('active', active);
      if (active) link.setAttribute('aria-current', 'location');
      else link.removeAttribute('aria-current');
    });
    $('currentSection').textContent = visible.target.id.replace(/^[a-z]/, (c) => c.toUpperCase());
  }, { rootMargin: '-20% 0px -65% 0px', threshold: [0, .2, .5] });
  sections.forEach((section) => observer.observe(section));
}

$('decodeBtn').addEventListener('click', decodeIoctl);
$('ioctlInput').addEventListener('keydown', (event) => { if (event.key === 'Enter') decodeIoctl(); });
$('refreshBtn').addEventListener('click', () => loadDashboard());
$('exportEvidenceBtn').addEventListener('click', exportEvidenceReport);
$('moduleSearch').addEventListener('input', () => renderModules());
$('moduleFilter').addEventListener('change', () => renderModules());
$('clearHistoryBtn').addEventListener('click', () => {
  state.history = []; saveHistory(); renderHistory(); toast('Local decode history cleared.');
});
$('decodeHistory').addEventListener('click', (event) => {
  const button = event.target.closest('[data-history-code]');
  if (!button) return;
  $('ioctlInput').value = button.dataset.historyCode;
  decodeIoctl();
});
document.querySelectorAll('[data-code]').forEach((button) => button.addEventListener('click', () => {
  $('ioctlInput').value = button.dataset.code;
  decodeIoctl();
}));
$('clearActivityBtn').addEventListener('click', () => {
  state.activity = []; renderActivity(); toast('Activity log cleared.');
});
$('menuBtn').addEventListener('click', () => {
  const expanded = $('menuBtn').getAttribute('aria-expanded') === 'true';
  $('menuBtn').setAttribute('aria-expanded', String(!expanded));
  $('sidebar').classList.toggle('mobile-open', !expanded);
});
document.querySelectorAll('.nav-item').forEach((link) => link.addEventListener('click', () => {
  $('sidebar').classList.remove('mobile-open');
  $('menuBtn').setAttribute('aria-expanded', 'false');
}));

loadHistory();
updateClock();
window.setInterval(updateClock, 1000);
setupNavigation();
addActivity('Dashboard initialized', 'Waiting for local backend connection.', 'green');
loadDashboard({ quiet: true });
