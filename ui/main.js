/**
 * Vosk STT Model Selector for Astra
 * Full Tri-Lingual Localization: RU (Русский) / EN (English) / UK (Українська)
 * Reacts dynamically to interface language changes in Astra
 */

const I18N = {
  ru: {
    title: "Модели",
    desc: "Выбери модель в списке и скачай её файлы, если они ещё не установлены.",
    download: "Скачать",
    cancel: "Отменить",
    delete: "Удалить",
    selected: "Выбран",
    select: "Выбрать",
    connecting: "Подключение...",
    extracting: "Распаковка архива...",
    mb_s: "МБ/с",
    sec: "с",
    unit_mb: "МБ"
  },
  en: {
    title: "Models",
    desc: "Select a model from the list and download its files if they are not installed yet.",
    download: "Download",
    cancel: "Cancel",
    delete: "Delete",
    selected: "Selected",
    select: "Select",
    connecting: "Connecting...",
    extracting: "Extracting archive...",
    mb_s: "MB/s",
    sec: "s",
    unit_mb: "MB"
  },
  uk: {
    title: "Моделі",
    desc: "Обери модель у списку та завантаж її файли, якщо вони ще не встановлені.",
    download: "Завантажити",
    cancel: "Скасувати",
    delete: "Видалити",
    selected: "Обрано",
    select: "Обрати",
    connecting: "Підключення...",
    extracting: "Розпакування архіву...",
    mb_s: "МБ/с",
    sec: "с",
    unit_mb: "МБ"
  }
};

const MODEL_LANG_NAMES = {
  ru: {
    ru: 'Русский',
    en: 'Английский (US)',
    de: 'Немецкий',
    fr: 'Французский',
    es: 'Испанский',
    it: 'Итальянский',
    uk: 'Украинский',
    tr: 'Турецкий',
    pt: 'Португальский',
    pl: 'Польский',
    ja: 'Японский',
    cn: 'Китайский',
    ko: 'Корейский',
    uz: 'Узбекский',
    kz: 'Казахский'
  },
  en: {
    ru: 'Russian',
    en: 'English (US)',
    de: 'German',
    fr: 'French',
    es: 'Spanish',
    it: 'Italian',
    uk: 'Ukrainian',
    tr: 'Turkish',
    pt: 'Portuguese',
    pl: 'Polish',
    ja: 'Japanese',
    cn: 'Chinese',
    ko: 'Korean',
    uz: 'Uzbek',
    kz: 'Kazakh'
  },
  uk: {
    ru: 'Російська',
    en: 'Англійська (US)',
    de: 'Німецька',
    fr: 'Французька',
    es: 'Іспанська',
    it: 'Італійська',
    uk: 'Українська',
    tr: 'Турецька',
    pt: 'Португальська',
    pl: 'Польська',
    ja: 'Японська',
    cn: 'Китайська',
    ko: 'Корейська',
    uz: 'Узбецька',
    kz: 'Казахська'
  }
};

const ALL_MODELS = [
  { id: 'vosk-model-small-ru-0.22', langKey: 'ru', size: 45 },
  { id: 'vosk-model-small-en-us-0.15', langKey: 'en', size: 40 },
  { id: 'vosk-model-small-de-0.15', langKey: 'de', size: 45 },
  { id: 'vosk-model-small-fr-0.22', langKey: 'fr', size: 41 },
  { id: 'vosk-model-small-es-0.42', langKey: 'es', size: 39 },
  { id: 'vosk-model-small-it-0.22', langKey: 'it', size: 48 },
  { id: 'vosk-model-small-uk-v3-nano', langKey: 'uk', size: 73 },
  { id: 'vosk-model-small-tr-0.3', langKey: 'tr', size: 35 },
  { id: 'vosk-model-small-pt-0.3', langKey: 'pt', size: 31 },
  { id: 'vosk-model-small-pl-0.22', langKey: 'pl', size: 50 },
  { id: 'vosk-model-small-ja-0.22', langKey: 'ja', size: 48 },
  { id: 'vosk-model-small-cn-0.22', langKey: 'cn', size: 42 },
  { id: 'vosk-model-small-ko-0.22', langKey: 'ko', size: 82 },
  { id: 'vosk-model-small-uz-0.22', langKey: 'uz', size: 49 },
  { id: 'vosk-model-small-kz-0.42', langKey: 'kz', size: 58 }
];

let state = {
  app_language: 'ru',
  models: ALL_MODELS.map(m => ({
    id: m.id,
    size_mb: m.size,
    downloaded: m.id === 'vosk-model-small-ru-0.22',
    is_active: m.id === 'vosk-model-small-ru-0.22'
  })),
  active_model_id: 'vosk-model-small-ru-0.22',
  selected_model_id: 'vosk-model-small-ru-0.22',
  is_dropdown_open: false,
  download_progress: {
    is_downloading: false,
    model_id: '',
    progress_percent: 0,
    stats_line: '',
    status: ''
  }
};

function getCurrentLang() {
  let lang = state.app_language || '';
  if (!lang && window.astra?.getUiEnvironmentSnapshot) {
    lang = window.astra.getUiEnvironmentSnapshot()?.language || '';
  }
  if (!lang && document.documentElement.lang) {
    lang = document.documentElement.lang;
  }
  if (!lang && navigator.language) {
    lang = navigator.language;
  }
  lang = (lang || 'ru').toLowerCase().slice(0, 2);
  if (lang === 'uk' || lang === 'ua') return 'uk';
  if (lang === 'en' || lang === 'eu') return 'en';
  return 'ru';
}

function t(key) {
  const lang = getCurrentLang();
  return (I18N[lang] && I18N[lang][key]) || I18N.ru[key] || key;
}

function getModelDisplayName(modelItem) {
  const lang = getCurrentLang();
  const mDef = ALL_MODELS.find(x => x.id === modelItem.id) || modelItem;
  const langName = (MODEL_LANG_NAMES[lang] && MODEL_LANG_NAMES[lang][mDef.langKey]) || mDef.langKey || '';
  return `Vosk Small ${langName}`;
}

function getModelDisplaySize(modelItem) {
  const unit = t('unit_mb');
  const mDef = ALL_MODELS.find(x => x.id === modelItem.id) || modelItem;
  return `${mDef.size || modelItem.size_mb || 45} ${unit}`;
}

function setLanguage(lang) {
  if (!lang) return;
  const norm = lang.toLowerCase().slice(0, 2);
  const target = (norm === 'uk' || norm === 'ua') ? 'uk' : (norm === 'en' || norm === 'eu') ? 'en' : 'ru';
  if (state.app_language !== target) {
    state.app_language = target;
    document.documentElement.lang = target;
    render();
  }
}

window.__setVoskLang = setLanguage;
window.__getVoskLang = getCurrentLang;

function getAstra() {
  return window.astra || null;
}

async function callBackend(method, args) {
  const astra = getAstra();
  if (astra && typeof astra.callBackend === 'function') {
    try {
      const res = await astra.callBackend(method, args || {});
      return typeof res === 'string' ? JSON.parse(res) : res;
    } catch (e) {
      console.warn('Backend call failed:', method, e);
    }
  }
  return null;
}

async function fetchStatus() {
  const data = await callBackend('get_state', {});
  if (data) {
    if (data.models) state.models = data.models;
    if (data.active_model_id) {
      state.active_model_id = data.active_model_id;
      if (!state.selected_model_id) {
        state.selected_model_id = data.active_model_id;
      }
    }
    if (data.download_progress) {
      state.download_progress = data.download_progress;
    }
    if (data.app_language) {
      setLanguage(data.app_language);
    }
  }
}

let pollTimer = null;
function startProgressPolling() {
  if (pollTimer) clearInterval(pollTimer);
  pollTimer = setInterval(async () => {
    const data = await callBackend('get_state', {});
    if (data) {
      if (data.models) state.models = data.models;
      if (data.active_model_id) state.active_model_id = data.active_model_id;
      if (data.app_language) setLanguage(data.app_language);
      if (data.download_progress) {
        state.download_progress = data.download_progress;
        if (!data.download_progress.is_downloading) {
          clearInterval(pollTimer);
          pollTimer = null;
          await fetchStatus();
          render();
          return;
        }
      }
      render();
    }
  }, 300);
}

async function onDownload(modelId) {
  state.download_progress = {
    is_downloading: true,
    model_id: modelId,
    progress_percent: 0,
    stats_line: '',
    status: t('connecting')
  };
  render();
  await callBackend('download_model', { model_id: modelId });
  startProgressPolling();
}

async function onCancelDownload() {
  if (pollTimer) {
    clearInterval(pollTimer);
    pollTimer = null;
  }
  state.download_progress = {
    is_downloading: false,
    model_id: '',
    progress_percent: 0,
    stats_line: '',
    status: ''
  };
  render();
  await callBackend('cancel_download', {});
  await fetchStatus();
  render();
}

async function onDelete(modelId) {
  await callBackend('delete_model', { model_id: modelId });
  const localModel = state.models.find(m => m.id === modelId);
  if (localModel) {
    localModel.downloaded = false;
    localModel.is_active = false;
  }
  await fetchStatus();
  render();
}

async function onSelectActive(modelId) {
  state.active_model_id = modelId;
  await callBackend('set_active_model', { model_id: modelId });
  await fetchStatus();
  render();
}

function createDownloadProgressCard(modelItem, statsLine, pct) {
  const card = document.createElement('div');
  card.className = 'download-card-progress';

  const header = document.createElement('div');
  header.className = 'download-card-header';

  const title = document.createElement('div');
  title.className = 'download-card-title';
  title.textContent = getModelDisplayName(modelItem);
  header.appendChild(title);

  const stats = document.createElement('div');
  stats.className = 'download-card-stats';
  stats.textContent = statsLine || `${pct}% · -- ${t('mb_s')} · --${t('sec')}`;
  header.appendChild(stats);

  card.appendChild(header);

  const track = document.createElement('div');
  track.className = 'download-progress-track';

  const fill = document.createElement('div');
  fill.className = 'download-progress-fill';
  fill.style.width = `${Math.max(4, Math.min(100, pct || 4))}%`;
  track.appendChild(fill);

  card.appendChild(track);

  const cancelBtn = document.createElement('button');
  cancelBtn.className = 'btn-cancel-download';
  cancelBtn.textContent = t('cancel');
  cancelBtn.addEventListener('click', (e) => {
    e.stopPropagation();
    onCancelDownload();
  });
  card.appendChild(cancelBtn);

  return card;
}

function createActiveSelectedCard(modelItem) {
  const card = document.createElement('div');
  card.className = 'main-active-card card-row-between';

  const left = document.createElement('div');
  left.className = 'opt-info';

  const nameEl = document.createElement('div');
  nameEl.className = 'opt-title';
  nameEl.textContent = getModelDisplayName(modelItem);
  left.appendChild(nameEl);

  const sizeEl = document.createElement('div');
  sizeEl.className = 'opt-size';
  sizeEl.textContent = getModelDisplaySize(modelItem);
  left.appendChild(sizeEl);

  card.appendChild(left);

  const right = document.createElement('div');
  right.className = 'card-actions-right';

  const badge = document.createElement('div');
  badge.className = 'badge-vybran';
  badge.textContent = t('selected');
  right.appendChild(badge);

  const trashBtn = document.createElement('button');
  trashBtn.className = 'btn-fast-delete';
  trashBtn.title = t('delete');
  trashBtn.innerHTML = `
    <svg viewBox="0 0 24 24">
      <path d="M3 6h18"/>
      <path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/>
      <path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/>
      <line x1="10" y1="11" x2="10" y2="17"/>
      <line x1="14" y1="11" x2="14" y2="17"/>
    </svg>
  `;
  trashBtn.addEventListener('click', (e) => {
    e.stopPropagation();
    onDelete(modelItem.id);
  });
  right.appendChild(trashBtn);

  card.appendChild(right);
  return card;
}

function render() {
  const app = document.getElementById('app');
  if (!app) return;

  const existingPopup = app.querySelector('.dropdown-popup');
  const savedScroll = existingPopup ? existingPopup.scrollTop : 0;

  app.innerHTML = '';

  const container = document.createElement('div');
  container.className = 'container';

  // 1. Header (Localized)
  const title = document.createElement('div');
  title.className = 'header-title';
  title.textContent = t('title');
  container.appendChild(title);

  const desc = document.createElement('div');
  desc.className = 'header-desc';
  desc.textContent = t('desc');
  container.appendChild(desc);

  const selectedModel = state.models.find(m => m.id === state.selected_model_id)
    || state.models.find(m => m.id === state.active_model_id)
    || state.models[0];

  const isDownloaded = selectedModel && (selectedModel.downloaded || selectedModel.is_active);
  const isDownloading = state.download_progress.is_downloading && state.download_progress.model_id === selectedModel.id;

  // 2. Select box header
  const selectBox = document.createElement('div');
  selectBox.className = `select-box ${state.is_dropdown_open ? 'open' : ''}`;

  const selectVal = document.createElement('span');
  selectVal.className = 'select-value';
  selectVal.textContent = getModelDisplayName(selectedModel);
  selectBox.appendChild(selectVal);

  const chevron = document.createElement('span');
  chevron.className = 'select-chevron';
  chevron.innerHTML = `
    <svg viewBox="0 0 24 24">
      <polyline points="6 9 12 15 18 9"/>
    </svg>
  `;
  selectBox.appendChild(chevron);

  selectBox.addEventListener('click', (e) => {
    e.stopPropagation();
    state.is_dropdown_open = !state.is_dropdown_open;
    render();
  });

  container.appendChild(selectBox);

  // 3. Dropdown popup (when open)
  if (state.is_dropdown_open) {
    const popup = document.createElement('div');
    popup.className = 'dropdown-popup show';

    state.models.forEach(m => {
      const isThisActive = m.id === state.active_model_id || m.is_active;
      const isThisDownloaded = m.downloaded || isThisActive;
      const isThisDownloading = state.download_progress.is_downloading && state.download_progress.model_id === m.id;
      const isThisSelected = m.id === state.selected_model_id;

      if (isThisDownloading) {
        const dlCard = createDownloadProgressCard(
          m,
          state.download_progress.stats_line,
          state.download_progress.progress_percent
        );
        popup.appendChild(dlCard);
      } else if (isThisActive) {
        const optCard = document.createElement('div');
        optCard.className = 'opt-card active-selected card-row-between';

        const left = document.createElement('div');
        left.className = 'opt-info';
        const nameEl = document.createElement('div');
        nameEl.className = 'opt-title';
        nameEl.textContent = getModelDisplayName(m);
        left.appendChild(nameEl);
        const sizeEl = document.createElement('div');
        sizeEl.className = 'opt-size';
        sizeEl.textContent = getModelDisplaySize(m);
        left.appendChild(sizeEl);
        optCard.appendChild(left);

        const right = document.createElement('div');
        right.className = 'card-actions-right';

        const badge = document.createElement('div');
        badge.className = 'badge-vybran';
        badge.textContent = t('selected');
        right.appendChild(badge);

        const trashBtn = document.createElement('button');
        trashBtn.className = 'btn-fast-delete';
        trashBtn.title = t('delete');
        trashBtn.innerHTML = `
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" style="width:15px;height:15px;min-width:15px;max-width:15px;display:block;">
            <path d="M3 6h18"/>
            <path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/>
            <path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/>
            <line x1="10" y1="11" x2="10" y2="17"/>
            <line x1="14" y1="11" x2="14" y2="17"/>
          </svg>
        `;
        trashBtn.addEventListener('click', (e) => {
          e.stopPropagation();
          onDelete(m.id);
        });
        right.appendChild(trashBtn);

        optCard.appendChild(right);
        optCard.addEventListener('click', (e) => {
          e.stopPropagation();
          state.selected_model_id = m.id;
          render();
        });
        popup.appendChild(optCard);
      } else if (isThisDownloaded) {
        const optCard = document.createElement('div');
        optCard.className = `opt-card ${isThisSelected ? 'selected' : ''} card-row-between`;

        const left = document.createElement('div');
        left.className = 'opt-info';
        const nameEl = document.createElement('div');
        nameEl.className = 'opt-title';
        nameEl.textContent = getModelDisplayName(m);
        left.appendChild(nameEl);
        const sizeEl = document.createElement('div');
        sizeEl.className = 'opt-size';
        sizeEl.textContent = getModelDisplaySize(m);
        left.appendChild(sizeEl);
        optCard.appendChild(left);

        const right = document.createElement('div');
        right.className = 'card-actions-right';

        const trashBtn = document.createElement('button');
        trashBtn.className = 'btn-fast-delete';
        trashBtn.title = t('delete');
        trashBtn.innerHTML = `
          <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" style="width:15px;height:15px;min-width:15px;max-width:15px;display:block;">
            <path d="M3 6h18"/>
            <path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/>
            <path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/>
            <line x1="10" y1="11" x2="10" y2="17"/>
            <line x1="14" y1="11" x2="14" y2="17"/>
          </svg>
        `;
        trashBtn.addEventListener('click', (e) => {
          e.stopPropagation();
          onDelete(m.id);
        });
        right.appendChild(trashBtn);

        optCard.appendChild(right);
        optCard.addEventListener('click', (e) => {
          e.stopPropagation();
          state.selected_model_id = m.id;
          onSelectActive(m.id);
        });
        popup.appendChild(optCard);
      } else {
        const optCard = document.createElement('div');
        optCard.className = `opt-card ${isThisSelected ? 'selected' : ''}`;

        const left = document.createElement('div');
        left.className = 'opt-info';
        const nameEl = document.createElement('div');
        nameEl.className = 'opt-title';
        nameEl.textContent = getModelDisplayName(m);
        left.appendChild(nameEl);
        const sizeEl = document.createElement('div');
        sizeEl.className = 'opt-size';
        sizeEl.textContent = getModelDisplaySize(m);
        left.appendChild(sizeEl);
        optCard.appendChild(left);

        if (isThisSelected) {
          const dlBtn = document.createElement('button');
          dlBtn.className = 'opt-btn opt-btn-download';
          dlBtn.textContent = t('download');
          dlBtn.addEventListener('click', (e) => {
            e.stopPropagation();
            onDownload(m.id);
          });
          optCard.appendChild(dlBtn);
        }

        optCard.addEventListener('click', (e) => {
          e.stopPropagation();
          state.selected_model_id = m.id;
          render();
        });
        popup.appendChild(optCard);
      }
    });

    container.appendChild(popup);
  } else {
    // 4. Closed state view
    if (isDownloading) {
      const dlCard = createDownloadProgressCard(
        selectedModel,
        state.download_progress.stats_line,
        state.download_progress.progress_percent
      );
      container.appendChild(dlCard);
    } else if (isDownloaded) {
      const delBtn = document.createElement('button');
      delBtn.className = 'btn-action-primary btn-action-delete';
      delBtn.textContent = t('delete');
      delBtn.addEventListener('click', (e) => {
        e.stopPropagation();
        onDelete(selectedModel.id);
      });
      container.appendChild(delBtn);
    } else {
      const dlBtn = document.createElement('button');
      dlBtn.className = 'btn-action-primary btn-action-download';
      dlBtn.textContent = t('download');
      dlBtn.addEventListener('click', (e) => {
        e.stopPropagation();
        onDownload(selectedModel.id);
      });
      container.appendChild(dlBtn);
    }
  }

  app.appendChild(container);

  if (savedScroll > 0) {
    const newPopup = container.querySelector('.dropdown-popup');
    if (newPopup) {
      newPopup.scrollTop = savedScroll;
      requestAnimationFrame(() => {
        if (newPopup) newPopup.scrollTop = savedScroll;
      });
    }
  }
}

// Global outside click handler
document.addEventListener('click', () => {
  if (state.is_dropdown_open) {
    state.is_dropdown_open = false;
    render();
  }
});

// React to Astra interface language changes in real-time
if (window.astra?.on) {
  try {
    window.astra.on('uiEnvironmentChange', (env) => {
      if (env && env.language) setLanguage(env.language);
    });
    window.astra.on('languageChange', (lang) => {
      if (lang) setLanguage(lang);
    });
  } catch (e) {}
}

const langObserver = new MutationObserver(() => {
  const htmlLang = document.documentElement.lang;
  if (htmlLang) setLanguage(htmlLang);
});
langObserver.observe(document.documentElement, { attributes: true, attributeFilter: ['lang'] });

async function init() {
  render();
  for (let i = 0; i < 20; i++) {
    if (window.astra) break;
    await new Promise(r => setTimeout(r, 100));
  }
  if (window.astra?.getUiEnvironment) {
    try {
      const env = await window.astra.getUiEnvironment();
      if (env && env.language) setLanguage(env.language);
    } catch (e) {}
  }
  await fetchStatus();
  render();
}

init();
