(() => {
  const $ = (sel) => document.querySelector(sel);
  const view = $('#view');
  const topbar = $('#topbar');
  const bottomNav = $('#bottomNav');
  const toastEl = $('#toast');

  const I18N = {
    en: {
      app_title: 'Library Manager',
      logout: 'Logout',
      nav_borrow: 'Borrow',
      nav_books: 'Books',
      nav_users: 'Users',
      nav_analysis: 'Analysis',
      login_sub: 'Admin Login (.env credentials)',
      username: 'Username',
      password: 'Password',
      sign_in: 'Sign In',
      borrow_tab: 'Borrow',
      return_tab: 'Return',
      book_qr_uuid: 'Book QR UUID',
      user_qr_uuid: 'User QR UUID',
      scan: 'Scan',
      record_borrow: 'Record Borrow',
      record_return: 'Record Return',
      currently_borrowed: 'Currently Borrowed',
      refresh: 'Refresh',
      no_active_borrows: 'No active borrows.',
      confirm_borrow: 'Confirm Borrow',
      confirm_return: 'Confirm Return',
      action: 'Action',
      book: 'Book',
      user: 'User',
      confirm: 'Confirm',
      cancel: 'Cancel',
      books: 'Books',
      users: 'Users',
      add_book: '+ Add Book',
      add_book_title: 'Add Book',
      edit_book: 'Edit Book',
      save_book: 'Save Book',
      add_user: '+ Add User',
      add_user_title: 'Add User',
      edit_user: 'Edit User',
      save_user: 'Save User',
      qr_uuid_rep: 'QR UUID (replaceable)',
      book_name: 'Name',
      writer: 'Writer',
      edition: 'Edition',
      year: 'Year',
      pages: 'Pages',
      user_name: 'Name',
      position: 'Position',
      department: 'Department',
      phone: 'Phone',
      address: 'Address',
      search: 'Search',
      analysis: 'Analysis',
      details: 'Details',
      replace_qr: 'Replace QR',
      edit: 'Edit',
      delete: 'Delete',
      available: 'Available',
      borrowed: 'Borrowed',
      summary: 'Summary',
      per_user: 'Per User',
      per_book: 'Per Book',
      borrows: 'Borrows',
      returns: 'Returns',
      active: 'Active',
      active_borrows: 'Active Borrows',
      recent_activity: 'Recent Activity',
      all_returned: 'All books are returned.',
      no_activity: 'No activity yet.',
      analysis_by_user: 'Analysis by User',
      analysis_by_book: 'Analysis by Book',
      currently_holding: 'Currently Holding',
      current_holder: 'Current Holder',
      history: 'History',
      none: 'None',
      no_history: 'No history',
      back: '← Back',
      status: 'Status',
      out: 'Out',
      in_lib: 'In',
      use: 'Use',
      scan_qr_title: 'Scan QR Code',
      manual_uuid_label: 'Or enter / hardware-scan UUID',
      confirm_logout: 'Confirm Logout',
      logout_confirm_msg: 'Are you sure you want to log out?',
      cover_photo: 'Cover Photo',
      user_photo: 'Photo (ID / Face)',
      camera: 'Camera',
      choose_file: 'File',
      remove_photo: 'Remove',
      filter_all: 'All',
      filter_not_returned: 'Not Returned',
      filter_damaged: 'Damaged',
      days_out: 'days',
      book_condition: 'Condition',
      good_cond: 'Good',
      damaged_cond: 'Damaged',
      user_status: 'Status',
      active_status: 'Active',
      inactive_status: 'Inactive',
      mark_damaged_on_return: 'Book is damaged',
      prev: '← Prev',
      next: 'Next →',
      download_backup: 'Download SQLite Backup',
      change_password: 'Change Password',
      current_password: 'Current Password',
      new_password: 'New Password (min 8 chars)',
      confirm_password: 'Confirm New Password',
      password_min_8: 'Password must be at least 8 characters',
      password_mismatch: 'Passwords do not match',
      password_updated: 'Password updated',
    },
    my: {
      app_title: 'စာကြည့်တိုက် စီမံခန့်ခွဲမှု',
      logout: 'ထွက်ရန်',
      nav_borrow: 'ငှား/အပ်',
      nav_books: 'စာအုပ်များ',
      nav_users: 'အသုံးပြုသူများ',
      nav_analysis: 'စာရင်း',
      login_sub: 'စီမံခန့်ခွဲသူ ဝင်ရောက်ရန် (.env)',
      username: 'အသုံးပြုသူအမည်',
      password: 'စကားဝှက်',
      sign_in: 'ဝင်မည်',
      borrow_tab: 'ငှားရမ်း',
      return_tab: 'ပြန်အပ်',
      book_qr_uuid: 'စာအုပ် QR UUID',
      user_qr_uuid: 'အသုံးပြုသူ QR UUID',
      scan: 'စကင်န်',
      record_borrow: 'ငှားရမ်းမည်',
      record_return: 'ပြန်အပ်မည်',
      currently_borrowed: 'လက်ရှိ ငှားရမ်းထားသော စာအုပ်များ',
      refresh: 'ပြန်စစ်',
      no_active_borrows: 'လက်ရှိ ငှားရမ်းထားခြင်း မရှိပါ။',
      confirm_borrow: 'ငှားရမ်းမှု အတည်ပြုရန်',
      confirm_return: 'ပြန်အပ်မှု အတည်ပြုရန်',
      action: 'လုပ်ဆောင်ချက်',
      book: 'စာအုပ်',
      user: 'အသုံးပြုသူ',
      confirm: 'အတည်ပြု',
      cancel: 'ပယ်ဖျက်',
      books: 'စာအုပ်များ',
      users: 'အသုံးပြုသူများ',
      add_book: '+ စာအုပ်',
      add_book_title: 'စာအုပ်သစ်ထည့်မည်',
      edit_book: 'စာအုပ် ပြင်ရန်',
      save_book: 'သိမ်းမည်',
      add_user: '+ အသုံးပြုသူ',
      add_user_title: 'အသုံးပြုသူအသစ်ထည့်မည်',
      edit_user: 'အသုံးပြုသူ ပြင်ရန်',
      save_user: 'သိမ်းမည်',
      qr_uuid_rep: 'QR UUID (အစားထိုးနိုင်သည်)',
      book_name: 'စာအုပ်အမည်',
      writer: 'စာရေးဆရာအမည်',
      edition: 'ထုတ်ဝေသည့်အကြိမ်',
      year: 'ထုတ်ဝေသည့်နှစ်',
      pages: 'စာမျက်နှာ အရေအတွက်',
      user_name: 'အမည်',
      position: 'ရာထူး',
      department: 'ဌာန',
      phone: 'ဖုန်းနံပါတ်',
      address: 'လိပ်စာ',
      search: 'ရှာရန်',
      analysis: 'စာရင်း',
      details: 'အသေးစိတ်',
      replace_qr: 'QR လဲ',
      edit: 'ပြင်',
      delete: 'ဖျက်',
      available: 'ရှိသည်',
      borrowed: 'ငှားထား',
      summary: 'အနှစ်ချုပ်',
      per_user: 'တစ်ဦးချင်း',
      per_book: 'တစ်အုပ်ချင်း',
      borrows: 'ငှားရမ်းမှု',
      returns: 'ပြန်အပ်မှု',
      active: 'လက်ရှိ',
      active_borrows: 'လက်ရှိ ငှားထားစာရင်း',
      recent_activity: 'လက်တလော ဆောင်ရွက်မှုများ',
      all_returned: 'စာအုပ်အားလုံး ပြန်အပ်ပြီးဖြစ်သည်။',
      no_activity: 'လှုပ်ရှားမှု မရှိသေးပါ။',
      analysis_by_user: 'အသုံးပြုသူအလိုက် စာရင်းအင်း',
      analysis_by_book: 'စာအုပ်အလိုက် စာရင်းအင်း',
      currently_holding: 'လက်ရှိ ငှားထားသော စာအုပ်များ',
      current_holder: 'လက်ရှိ ငှားထားသူ',
      history: 'မှတ်တမ်း',
      none: 'မရှိပါ',
      no_history: 'မှတ်တမ်း မရှိသေးပါ',
      back: '← နောက်',
      status: 'အခြေအနေ',
      out: 'ငှားထား',
      in_lib: 'ရှိသည်',
      use: 'သုံးမည်',
      scan_qr_title: 'QR ကုဒ် စကင်န်ဖတ်ရန်',
      manual_uuid_label: 'သို့မဟုတ် UUID ရိုက်ထည့် / စကင်န်ဖတ်ပါ',
      confirm_logout: 'ထွက်ရန် အတည်ပြုပါ',
      logout_confirm_msg: 'အကောင့်မှ ထွက်လိုသည်မှာ သေချာပါသလား?',
      cover_photo: 'စာအုပ်မျက်နှာဖုံး ဓာတ်ပုံ',
      user_photo: 'ဓာတ်ပုံ (မှတ်ပုံတင် / မျက်နှာ)',
      camera: 'ကင်မရာ',
      choose_file: 'ဖိုင်ရွေး',
      remove_photo: 'ဖယ်ရှား',
      filter_all: 'အားလုံး',
      filter_not_returned: 'ပြန်မအပ်သေး',
      filter_damaged: 'ပျက်စီး',
      days_out: 'ရက်',
      book_condition: 'စာအုပ်အခြေအနေ',
      good_cond: 'ကောင်းမွန်',
      damaged_cond: 'ပျက်စီး',
      user_status: 'အခြေအနေ',
      active_status: 'အသုံးပြုနေ',
      inactive_status: 'ရပ်နား',
      mark_damaged_on_return: 'စာအုပ်ပျက်စီးနေသည်',
      prev: '← ရှေ့',
      next: 'နောက် →',
      download_backup: 'SQLite အရန်သိမ်းဖိုင် ဒေါင်းလုဒ်',
      change_password: 'စကားဝှက်ပြောင်းရန်',
      current_password: 'လက်ရှိ စကားဝှက်',
      new_password: 'စကားဝှက်အသစ် (အနည်းဆုံး ၈ လုံး)',
      confirm_password: 'စကားဝှက်အသစ် အတည်ပြုရန်',
      password_min_8: 'စကားဝှက်သည် အနည်းဆုံး ၈ လုံး ရှိရမည်',
      password_mismatch: 'စကားဝှက်နှစ်ခု မတူညီပါ',
      password_updated: 'စကားဝှက် ပြောင်းလဲပြီးပါပြီ',
    },
  };

  const state = {
    lang: localStorage.getItem('lm_lang') === 'my' ? 'my' : 'en',
    user: null,
    borrowMode: 'borrow',
    borrowBookUuid: '',
    borrowUserUuid: '',
    bookPreview: null,
    userPreview: null,
    booksQuery: '',
    booksFilter: 'all',
    booksPage: 0,
    usersQuery: '',
    usersPage: 0,
    analysisTab: 'summary',
    bookDetailBack: '#/books',
    userDetailBack: '#/users',
  };

  function t(key) {
    return (I18N[state.lang] && I18N[state.lang][key]) || I18N.en[key] || key;
  }

  function applyI18nChrome() {
    $('#appTitle').textContent = t('app_title');
    $('#logoutBtn').textContent = t('logout');
    $('#langBtn').textContent = state.lang === 'en' ? 'မြန်မာ' : 'EN';
    $('#confirmCancelBtn').textContent = t('cancel');
    $('#confirmOkBtn').textContent = t('confirm');
    $('#scannerUseBtn').textContent = t('use');
    const manualLabel = document.querySelector('label[for="scannerManualInput"]');
    if (manualLabel) manualLabel.textContent = t('manual_uuid_label');
    document.querySelectorAll('[data-i18n]').forEach((el) => {
      el.textContent = t(el.dataset.i18n);
    });
  }

  function toggleLang() {
    state.lang = state.lang === 'en' ? 'my' : 'en';
    localStorage.setItem('lm_lang', state.lang);
    applyI18nChrome();
    route();
  }

  $('#langBtn').addEventListener('click', toggleLang);

  // Register Service Worker for PWA
  if ('serviceWorker' in navigator) {
    navigator.serviceWorker.register('/sw.js').catch(() => {});
  }

  function showToast(msg, type = 'ok') {
    toastEl.textContent = msg;
    toastEl.className = `toast ${type}`;
    toastEl.hidden = false;
    clearTimeout(showToast._t);
    showToast._t = setTimeout(() => {
      toastEl.hidden = true;
    }, 3000);
  }

  function esc(str) {
    return String(str ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  async function api(path, opts = {}) {
    const headers = { ...(opts.headers || {}) };
    if (opts.body && typeof opts.body !== 'string') {
      headers['Content-Type'] = 'application/json';
      opts.body = JSON.stringify(opts.body);
    }
    const res = await fetch(path, { ...opts, headers, credentials: 'same-origin' });
    let data = null;
    try {
      data = await res.json();
    } catch {
      data = null;
    }
    if (!res.ok) {
      if (res.status === 401 && !path.includes('/api/login')) {
        state.user = null;
        location.hash = '#/login';
      }
      throw new Error((data && data.error) || `Request failed (${res.status})`);
    }
    return data;
  }

  // Form & Confirmation Modals
  const formModal = $('#formModal');
  const formModalTitle = $('#formModalTitle');
  const formModalBody = $('#formModalBody');
  function openFormModal(title, html) {
    formModalTitle.textContent = title;
    formModalBody.innerHTML = html;
    formModal.hidden = false;
  }
  function closeFormModal() {
    formModal.hidden = true;
    formModalBody.innerHTML = '';
  }
  $('#closeFormModalBtn').addEventListener('click', closeFormModal);

  const confirmModal = $('#confirmModal');
  const confirmTitle = $('#confirmTitle');
  const confirmBody = $('#confirmBody');
  let confirmCallback = null;
  function openConfirmModal(title, html, onConfirm) {
    confirmTitle.textContent = title;
    confirmBody.innerHTML = html;
    confirmCallback = onConfirm;
    confirmModal.hidden = false;
  }
  function closeConfirmModal() {
    confirmModal.hidden = true;
    confirmCallback = null;
  }
  $('#closeConfirmBtn').addEventListener('click', closeConfirmModal);
  $('#confirmCancelBtn').addEventListener('click', closeConfirmModal);
  $('#confirmOkBtn').addEventListener('click', async () => {
    const cb = confirmCallback;
    closeConfirmModal();
    if (cb) await cb();
  });

  const PAGE_SIZE = 20;

  function bookPhotoUrl(b) {
    if (b.has_photo) return `/api/books/${b.id}/photo?v=${encodeURIComponent(b.updated_at || '')}`;
    return b.cover_photo || '';
  }

  function userPhotoUrl(u) {
    if (u.has_photo) return `/api/users/${u.id}/photo?v=${encodeURIComponent(u.updated_at || '')}`;
    return u.photo || '';
  }

  function showBookDetailModal(b) {
    const imgUrl = bookPhotoUrl(b);
    openFormModal(
      b.name,
      `
        ${imgUrl ? `<img src="${esc(imgUrl)}" class="photo-enlarged" alt="" />` : ''}
        <div class="detail-list">
          <div><strong>${t('book_name')}:</strong> ${esc(b.name)}</div>
          <div><strong>${t('writer')}:</strong> ${esc(b.writer || '-')}</div>
          <div><strong>${t('edition')}:</strong> ${esc(b.edition || '-')}</div>
          <div><strong>${t('year')}:</strong> ${b.year ?? '-'}</div>
          <div><strong>${t('pages')}:</strong> ${b.pages ?? '-'}</div>
          <div class="mono muted"><strong>ID:</strong> #${b.id} · <strong>UUID:</strong> ${esc(b.uuid)}</div>
          <div class="actions-row">
            <span class="badge ${b.is_borrowed ? 'badge-warn' : 'badge-ok'}">${b.is_borrowed ? t('borrowed') : t('available')}</span>
            ${b.is_borrowed && b.borrowed_days != null ? `<span class="badge badge-info">${b.borrowed_days} ${t('days_out')}</span>` : ''}
            <span class="badge ${b.is_damaged ? 'badge-danger' : 'badge-ok'}">${b.is_damaged ? t('damaged_cond') : t('good_cond')}</span>
          </div>
        </div>
      `
    );
  }

  function showUserDetailModal(u) {
    const imgUrl = userPhotoUrl(u);
    openFormModal(
      u.name,
      `
        ${imgUrl ? `<img src="${esc(imgUrl)}" class="photo-enlarged" alt="" />` : ''}
        <div class="detail-list">
          <div><strong>${t('user_name')}:</strong> ${esc(u.name)}</div>
          <div><strong>${t('position')}:</strong> ${esc(u.position || '-')}</div>
          <div><strong>${t('department')}:</strong> ${esc(u.department || '-')}</div>
          <div><strong>${t('phone')}:</strong> ${esc(u.phone || '-')}</div>
          <div><strong>${t('address')}:</strong> ${esc(u.address || '-')}</div>
          <div class="mono muted"><strong>ID:</strong> #${u.id} · <strong>UUID:</strong> ${esc(u.uuid)}</div>
          <div class="actions-row">
            <span class="badge ${u.is_active ? 'badge-ok' : 'badge-danger'}">${u.is_active ? t('active_status') : t('inactive_status')}</span>
            <span class="badge badge-info">${u.active_borrows} ${t('borrowed')}</span>
          </div>
        </div>
      `
    );
  }

  // QR Scanner Modal
  const scannerModal = $('#scannerModal');
  const scannerVideo = $('#scannerVideo');
  const scannerStatus = $('#scannerStatus');
  const scannerManualInput = $('#scannerManualInput');
  let scannerStream = null;
  let scannerRaf = null;
  let scannerCallback = null;

  function stopScanner() {
    if (scannerRaf) cancelAnimationFrame(scannerRaf);
    scannerRaf = null;
    if (scannerStream) {
      scannerStream.getTracks().forEach((t) => t.stop());
      scannerStream = null;
    }
    scannerVideo.srcObject = null;
    scannerModal.hidden = true;
  }

  async function openScanner(title, onResult) {
    scannerCallback = onResult;
    $('#scannerTitle').textContent = title || t('scan_qr_title');
    scannerManualInput.value = '';
    scannerModal.hidden = false;
    scannerStatus.textContent = 'Starting camera...';

    if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
      scannerStatus.textContent = 'Camera unavailable in this browser. Use manual or hardware scanner input below.';
      scannerManualInput.focus();
      return;
    }

    try {
      scannerStream = await navigator.mediaDevices.getUserMedia({
        video: { facingMode: { ideal: 'environment' } },
        audio: false,
      });
      scannerVideo.srcObject = scannerStream;
      await scannerVideo.play();

      if ('BarcodeDetector' in window) {
        const detector = new BarcodeDetector({ formats: ['qr_code'] });
        scannerStatus.textContent = 'Point camera at QR code...';
        const tick = async () => {
          if (scannerModal.hidden) return;
          try {
            if (scannerVideo.readyState >= 2) {
              const codes = await detector.detect(scannerVideo);
              if (codes && codes.length > 0 && codes[0].rawValue) {
                const val = codes[0].rawValue.trim();
                stopScanner();
                onResult(val);
                return;
              }
            }
          } catch {}
          scannerRaf = requestAnimationFrame(tick);
        };
        scannerRaf = requestAnimationFrame(tick);
      } else {
        scannerStatus.textContent = 'BarcodeDetector not supported on this browser. Enter or hardware-scan UUID below.';
        scannerManualInput.focus();
      }
    } catch (err) {
      scannerStatus.textContent = `Camera error: ${err.message}. Enter or hardware-scan UUID below.`;
      scannerManualInput.focus();
    }
  }

  $('#closeScannerBtn').addEventListener('click', stopScanner);
  $('#scannerUseBtn').addEventListener('click', () => {
    const val = scannerManualInput.value.trim();
    if (!val) return;
    const cb = scannerCallback;
    stopScanner();
    if (cb) cb(val);
  });
  scannerManualInput.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      $('#scannerUseBtn').click();
    }
  });

  // Client-side image resize & JPEG compression before upload
  function compressImageFile(file, maxDim = 640, quality = 0.72) {
    return new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onerror = () => reject(new Error('Failed to read image'));
      reader.onload = () => {
        const img = new Image();
        img.onerror = () => reject(new Error('Invalid image file'));
        img.onload = () => {
          let { width, height } = img;
          if (width > maxDim || height > maxDim) {
            if (width >= height) {
              height = Math.round((height * maxDim) / width);
              width = maxDim;
            } else {
              width = Math.round((width * maxDim) / height);
              height = maxDim;
            }
          }
          const canvas = document.createElement('canvas');
          canvas.width = width;
          canvas.height = height;
          const ctx = canvas.getContext('2d');
          ctx.drawImage(img, 0, 0, width, height);
          resolve(canvas.toDataURL('image/jpeg', quality));
        };
        img.src = reader.result;
      };
      reader.readAsDataURL(file);
    });
  }

  function setupPhotoPicker(prefix, initialValue, maxDim = 640) {
    let current = initialValue || '';
    const camInput = $(`#${prefix}CamInput`);
    const fileInput = $(`#${prefix}FileInput`);
    const preview = $(`#${prefix}Preview`);
    const clearBtn = $(`#${prefix}ClearBtn`);

    function renderPreview() {
      if (current) {
        preview.innerHTML = `<img src="${esc(current)}" class="photo-preview-img" alt="" />`;
        clearBtn.hidden = false;
      } else {
        preview.innerHTML = '';
        clearBtn.hidden = true;
      }
    }

    async function handleFile(e) {
      const file = e.target.files && e.target.files[0];
      if (!file) return;
      try {
        current = await compressImageFile(file, maxDim, 0.72);
        renderPreview();
      } catch (err) {
        showToast(err.message, 'error');
      }
      e.target.value = '';
    }

    $(`#${prefix}CamBtn`).addEventListener('click', () => camInput.click());
    $(`#${prefix}FileBtn`).addEventListener('click', () => fileInput.click());
    camInput.addEventListener('change', handleFile);
    fileInput.addEventListener('change', handleFile);
    clearBtn.addEventListener('click', () => {
      current = '';
      renderPreview();
    });

    renderPreview();
    return () => current;
  }

  $('#changePassBtn').addEventListener('click', () => {
    openFormModal(
      t('change_password'),
      `
        <form id="changePassForm">
          <div class="field">
            <label>${t('current_password')}</label>
            <input id="cpCurrent" type="password" required autocomplete="current-password" />
          </div>
          <div class="field">
            <label>${t('new_password')}</label>
            <input id="cpNew" type="password" required minlength="8" autocomplete="new-password" />
          </div>
          <div class="field">
            <label>${t('confirm_password')}</label>
            <input id="cpConfirm" type="password" required minlength="8" autocomplete="new-password" />
          </div>
          <button type="submit" class="btn btn-primary btn-block">${t('change_password')}</button>
        </form>
      `
    );

    $('#changePassForm').addEventListener('submit', async (e) => {
      e.preventDefault();
      const current_password = $('#cpCurrent').value;
      const new_password = $('#cpNew').value;
      const confirm_password = $('#cpConfirm').value;

      if (new_password.length < 8) {
        showToast(t('password_min_8'), 'error');
        return;
      }
      if (new_password !== confirm_password) {
        showToast(t('password_mismatch'), 'error');
        return;
      }

      try {
        await api('/api/change-password', {
          method: 'POST',
          body: { current_password, new_password },
        });
        closeFormModal();
        showToast(t('password_updated'));
      } catch (err) {
        showToast(err.message, 'error');
      }
    });
  });

  $('#logoutBtn').addEventListener('click', () => {
    openConfirmModal(
      t('confirm_logout'),
      `<p>${t('logout_confirm_msg')}</p>`,
      async () => {
        try {
          await api('/api/logout', { method: 'POST' });
        } catch {}
        state.user = null;
        location.hash = '#/login';
      }
    );
  });

  function setChrome(loggedIn, activeRoute) {
    topbar.hidden = !loggedIn;
    bottomNav.hidden = !loggedIn;
    view.classList.toggle('is-login', !loggedIn);
    bottomNav.querySelectorAll('.nav-item').forEach((el) => {
      el.classList.toggle('active', el.dataset.route === activeRoute);
    });
  }

  // Router (#/...)
  async function route() {
    applyI18nChrome();
    const hash = location.hash || '#/borrow';
    const clean = hash.replace(/^#\/?/, '');
    const parts = clean.split('/').filter(Boolean);
    const page = parts[0] || 'borrow';

    if (page === 'login') {
      setChrome(false, '');
      renderLogin();
      return;
    }

    if (!state.user) {
      try {
        const me = await api('/api/me');
        state.user = me.username;
      } catch {
        location.hash = '#/login';
        return;
      }
    }

    if (page === 'borrow') {
      setChrome(true, 'borrow');
      renderBorrow();
    } else if (page === 'books') {
      setChrome(true, 'books');
      if (parts[1]) {
        await renderBookDetail(parts[1]);
      } else {
        state.bookDetailBack = '#/books';
        await renderBooks();
      }
    } else if (page === 'users') {
      setChrome(true, 'users');
      if (parts[1]) {
        await renderUserDetail(parts[1]);
      } else {
        state.userDetailBack = '#/users';
        await renderUsers();
      }
    } else if (page === 'analysis') {
      setChrome(true, 'analysis');
      state.bookDetailBack = '#/analysis';
      state.userDetailBack = '#/analysis';
      await renderAnalysis();
    } else {
      location.hash = '#/borrow';
    }
  }

  window.addEventListener('hashchange', route);

  // 1. LOGIN
  function renderLogin() {
    view.innerHTML = `
      <div class="login-wrap card">
        <div style="display:flex;justify-content:flex-end;margin-bottom:0.25rem">
          <button type="button" class="btn btn-ghost btn-sm" id="loginLangBtn">${state.lang === 'en' ? 'မြန်မာ' : 'EN'}</button>
        </div>
        <div class="login-header">
          <img src="/icon.svg" alt="Library Manager" />
          <h2>${t('app_title')}</h2>
          <p class="muted small">${t('login_sub')}</p>
        </div>
        <form id="loginForm">
          <div class="field">
            <label for="loginUser">${t('username')}</label>
            <input id="loginUser" type="text" required autocomplete="username" />
          </div>
          <div class="field">
            <label for="loginPass">${t('password')}</label>
            <input id="loginPass" type="password" required autocomplete="current-password" />
          </div>
          <button class="btn btn-primary btn-block" type="submit">${t('sign_in')}</button>
        </form>
      </div>
    `;
    $('#loginLangBtn').addEventListener('click', toggleLang);
    $('#loginForm').addEventListener('submit', async (e) => {
      e.preventDefault();
      const username = $('#loginUser').value.trim();
      const password = $('#loginPass').value;
      try {
        const res = await api('/api/login', {
          method: 'POST',
          body: { username, password },
        });
        state.user = res.username;
        showToast('Logged in');
        location.hash = '#/borrow';
      } catch (err) {
        showToast(err.message, 'error');
      }
    });
  }

  // 2. BORROW & RETURN
  function renderBorrow() {
    const isBorrow = state.borrowMode === 'borrow';
    view.innerHTML = `
      <div class="card">
        <div class="segmented">
          <button type="button" class="seg-btn ${isBorrow ? 'active' : ''}" id="modeBorrow">${t('borrow_tab')}</button>
          <button type="button" class="seg-btn ${!isBorrow ? 'active' : ''}" id="modeReturn">${t('return_tab')}</button>
        </div>

        <div class="field">
          <label>${t('book_qr_uuid')}</label>
          <div class="input-row">
            <input id="brBookUuid" type="text" value="${esc(state.borrowBookUuid)}" placeholder="UUID..." />
            <button type="button" class="btn btn-secondary" id="scanBrBook">📷 ${t('scan')}</button>
          </div>
          <div id="bookPreviewBox"></div>
        </div>

        <div class="field">
          <label>${t('user_qr_uuid')}</label>
          <div class="input-row">
            <input id="brUserUuid" type="text" value="${esc(state.borrowUserUuid)}" placeholder="UUID..." />
            <button type="button" class="btn btn-secondary" id="scanBrUser">📷 ${t('scan')}</button>
          </div>
          <div id="userPreviewBox"></div>
        </div>

        ${
          !isBorrow
            ? `<label class="check-row" style="margin-bottom:0.75rem">
                 <input id="brReturnDamaged" type="checkbox" />
                 <span>${t('mark_damaged_on_return')}</span>
               </label>`
            : ''
        }

        <button type="button" class="btn btn-primary btn-block" id="submitBorrowReturn">
          ${isBorrow ? t('record_borrow') : t('record_return')}
        </button>
      </div>

      <div class="card">
        <div class="section-head">
          <h3>${t('currently_borrowed')}</h3>
          <button type="button" class="btn btn-ghost btn-sm" id="refreshActiveBtn">${t('refresh')}</button>
        </div>
        <div id="activeBorrowsList"><p class="muted small">...</p></div>
      </div>
    `;

    $('#modeBorrow').addEventListener('click', () => {
      if (state.borrowMode !== 'borrow') {
        state.borrowMode = 'borrow';
        state.borrowBookUuid = '';
        state.borrowUserUuid = '';
        state.bookPreview = null;
        state.userPreview = null;
        renderBorrow();
      }
    });
    $('#modeReturn').addEventListener('click', () => {
      if (state.borrowMode !== 'return') {
        state.borrowMode = 'return';
        state.borrowBookUuid = '';
        state.borrowUserUuid = '';
        state.bookPreview = null;
        state.userPreview = null;
        renderBorrow();
      }
    });

    const bookInput = $('#brBookUuid');
    const userInput = $('#brUserUuid');

    async function lookupBook(uuid) {
      state.borrowBookUuid = uuid;
      const box = $('#bookPreviewBox');
      if (!uuid.trim()) {
        state.bookPreview = null;
        box.innerHTML = '';
        return null;
      }
      try {
        const b = await api(`/api/books/by-uuid/${encodeURIComponent(uuid.trim())}`);
        state.bookPreview = b;
        box.innerHTML = `<div class="preview-box found">
          <strong>#${b.id} ${esc(b.name)}</strong> — ${esc(b.writer || '-')}
          <span class="badge ${b.is_borrowed ? 'badge-warn' : 'badge-ok'}">${b.is_borrowed ? t('borrowed') : t('available')}</span>
        </div>`;
        return b;
      } catch (err) {
        state.bookPreview = null;
        box.innerHTML = `<div class="preview-box missing">${esc(err.message)}</div>`;
        return null;
      }
    }

    async function lookupUser(uuid) {
      state.borrowUserUuid = uuid;
      const box = $('#userPreviewBox');
      if (!uuid.trim()) {
        state.userPreview = null;
        box.innerHTML = '';
        return null;
      }
      try {
        const u = await api(`/api/users/by-uuid/${encodeURIComponent(uuid.trim())}`);
        state.userPreview = u;
        box.innerHTML = `<div class="preview-box found">
          <strong>#${u.id} ${esc(u.name)}</strong> — ${esc(u.position)} (${esc(u.department)})
          <span class="badge ${u.is_active ? 'badge-ok' : 'badge-danger'}">${u.is_active ? t('active_status') : t('inactive_status')}</span>
          <span class="badge badge-info">${u.active_borrows} ${t('active')}</span>
        </div>`;
        return u;
      } catch (err) {
        state.userPreview = null;
        box.innerHTML = `<div class="preview-box missing">${esc(err.message)}</div>`;
        return null;
      }
    }

    bookInput.addEventListener('change', () => lookupBook(bookInput.value));
    userInput.addEventListener('change', () => lookupUser(userInput.value));
    if (state.borrowBookUuid) lookupBook(state.borrowBookUuid);
    if (state.borrowUserUuid) lookupUser(state.borrowUserUuid);

    $('#scanBrBook').addEventListener('click', () => {
      openScanner(t('book_qr_uuid'), (val) => {
        bookInput.value = val;
        lookupBook(val);
      });
    });

    $('#scanBrUser').addEventListener('click', () => {
      openScanner(t('user_qr_uuid'), (val) => {
        userInput.value = val;
        lookupUser(val);
      });
    });

    $('#submitBorrowReturn').addEventListener('click', async () => {
      const book_uuid = bookInput.value.trim();
      const user_uuid = userInput.value.trim();
      if (!book_uuid || !user_uuid) {
        showToast('Please scan or enter both Book UUID and User UUID', 'error');
        return;
      }

      const book =
        state.bookPreview && state.bookPreview.uuid === book_uuid
          ? state.bookPreview
          : await lookupBook(book_uuid);
      const user =
        state.userPreview && state.userPreview.uuid === user_uuid
          ? state.userPreview
          : await lookupUser(user_uuid);

      if (!book || !user) {
        showToast('Valid Book and User are required', 'error');
        return;
      }

      const isDamagedReturn = state.borrowMode === 'return' && $('#brReturnDamaged') ? $('#brReturnDamaged').checked : false;
      const actionLabel = state.borrowMode === 'borrow' ? t('confirm_borrow') : t('confirm_return');
      const actionVerb = state.borrowMode === 'borrow' ? t('borrow_tab') : t('return_tab');
      openConfirmModal(
        actionLabel,
        `<p><strong>${t('action')}:</strong> ${actionVerb}</p>
         <p><strong>${t('book')}:</strong> ${esc(book.name)}</p>
         <p><strong>${t('user')}:</strong> ${esc(user.name)}</p>
         ${
           state.borrowMode === 'return'
             ? `<p><strong>${t('book_condition')}:</strong> ${isDamagedReturn ? t('damaged_cond') : t('good_cond')}</p>`
             : ''
         }`,
        async () => {
          try {
            const endpoint = state.borrowMode === 'borrow' ? '/api/borrow' : '/api/return';
            const payload =
              state.borrowMode === 'borrow'
                ? { book_uuid, user_uuid }
                : { book_uuid, user_uuid, is_damaged: isDamagedReturn };
            const rec = await api(endpoint, {
              method: 'POST',
              body: payload,
            });
            showToast(
              state.borrowMode === 'borrow'
                ? `Borrowed "${rec.book_name}" to ${rec.user_name}`
                : `Returned "${rec.book_name}" from ${rec.user_name}`
            );
            state.borrowBookUuid = '';
            state.borrowUserUuid = '';
            state.bookPreview = null;
            state.userPreview = null;
            renderBorrow();
          } catch (err) {
            showToast(err.message, 'error');
          }
        }
      );
    });

    async function loadActive() {
      const container = $('#activeBorrowsList');
      try {
        const summary = await api('/api/analysis/summary');
        if (!summary.active_borrows.length) {
          container.innerHTML = `<p class="muted small">${t('no_active_borrows')}</p>`;
          return;
        }
        container.innerHTML = summary.active_borrows
          .map(
            (a) => `
          <div class="list-item">
            <div class="item-top">
              <div>
                <div class="item-title">${esc(a.book_name)}</div>
                <div class="muted small">${t('user')}: ${esc(a.user_name)} (${esc(a.department || '-')})</div>
                <div class="muted small mono">${esc(a.borrowed_at)}</div>
              </div>
              <button type="button" class="btn btn-secondary btn-sm quick-ret"
                data-bu="${esc(a.book_uuid)}" data-uu="${esc(a.user_uuid)}"
                data-bname="${esc(a.book_name)}" data-uname="${esc(a.user_name)}">${t('return_tab')}</button>
            </div>
          </div>`
          )
          .join('');
        container.querySelectorAll('.quick-ret').forEach((btn) => {
          btn.addEventListener('click', () => {
            openConfirmModal(
              t('confirm_return'),
              `<p><strong>${t('action')}:</strong> ${t('return_tab')}</p>
               <p><strong>${t('book')}:</strong> ${esc(btn.dataset.bname)}</p>
               <p><strong>${t('user')}:</strong> ${esc(btn.dataset.uname)}</p>
               <label class="check-row">
                 <input id="quickRetDamaged" type="checkbox" />
                 <span>${t('mark_damaged_on_return')}</span>
               </label>`,
              async () => {
                try {
                  const is_damaged = !!($('#quickRetDamaged') && $('#quickRetDamaged').checked);
                  await api('/api/return', {
                    method: 'POST',
                    body: { book_uuid: btn.dataset.bu, user_uuid: btn.dataset.uu, is_damaged },
                  });
                  showToast('Returned!');
                  loadActive();
                } catch (err) {
                  showToast(err.message, 'error');
                }
              }
            );
          });
        });
      } catch (err) {
        container.innerHTML = `<p class="muted small">${esc(err.message)}</p>`;
      }
    }

    $('#refreshActiveBtn').addEventListener('click', loadActive);
    loadActive();
  }

  // 3. BOOKS
  function openBookModal(editing) {
    openFormModal(
      editing ? t('edit_book') : t('add_book_title'),
      `
        <form id="bookForm">
          <div class="field">
            <label>${t('qr_uuid_rep')}</label>
            <div class="input-row">
              <input id="bUuid" type="text" required value="${esc(editing ? editing.uuid : '')}" placeholder="UUID..." />
              <button type="button" class="btn btn-secondary" id="scanBookUuid">📷 ${t('scan')}</button>
            </div>
          </div>
          <div class="field">
            <label>${t('book_name')}</label>
            <input id="bName" type="text" required value="${esc(editing ? editing.name : '')}" />
          </div>
          <div class="field">
            <label>${t('writer')}</label>
            <input id="bWriter" type="text" value="${esc(editing ? editing.writer : '')}" />
          </div>
          <div class="grid-2">
            <div class="field">
              <label>${t('edition')}</label>
              <input id="bEdition" type="text" value="${esc(editing ? editing.edition : '')}" />
            </div>
            <div class="field">
              <label>${t('year')}</label>
              <input id="bYear" type="number" value="${editing && editing.year != null ? editing.year : ''}" />
            </div>
          </div>
          <div class="grid-2">
            <div class="field">
              <label>${t('pages')}</label>
              <input id="bPages" type="number" value="${editing && editing.pages != null ? editing.pages : ''}" />
            </div>
            <div class="field">
              <label>${t('book_condition')}</label>
              <select id="bDamaged">
                <option value="0" ${!editing || !editing.is_damaged ? 'selected' : ''}>${t('good_cond')}</option>
                <option value="1" ${editing && editing.is_damaged ? 'selected' : ''}>${t('damaged_cond')}</option>
              </select>
            </div>
          </div>
          <div class="field">
            <label>${t('cover_photo')}</label>
            <input id="bPhotoCamInput" type="file" accept="image/*" capture="environment" hidden />
            <input id="bPhotoFileInput" type="file" accept="image/*" hidden />
            <div class="actions-row" style="margin-top:0">
              <button type="button" class="btn btn-secondary btn-sm" id="bPhotoCamBtn">📷 ${t('camera')}</button>
              <button type="button" class="btn btn-ghost btn-sm" id="bPhotoFileBtn">📁 ${t('choose_file')}</button>
              <button type="button" class="btn btn-danger btn-sm" id="bPhotoClearBtn" hidden>${t('remove_photo')}</button>
            </div>
            <div id="bPhotoPreview" class="photo-preview-wrap"></div>
          </div>
          <button type="submit" class="btn btn-primary btn-block">${editing ? t('save_book') : t('add_book')}</button>
        </form>
      `
    );

    const getBookPhoto = setupPhotoPicker('bPhoto', editing ? editing.cover_photo : '', 640);

    $('#scanBookUuid').addEventListener('click', () => {
      openScanner(t('book_qr_uuid'), (val) => {
        $('#bUuid').value = val;
      });
    });

    $('#bookForm').addEventListener('submit', async (e) => {
      e.preventDefault();
      const yearVal = $('#bYear').value.trim();
      const pagesVal = $('#bPages').value.trim();
      const payload = {
        uuid: $('#bUuid').value.trim(),
        name: $('#bName').value.trim(),
        writer: $('#bWriter').value.trim(),
        edition: $('#bEdition').value.trim(),
        year: yearVal ? Number(yearVal) : null,
        pages: pagesVal ? Number(pagesVal) : null,
        cover_photo: getBookPhoto(),
        is_damaged: $('#bDamaged').value === '1',
      };
      try {
        if (editing) {
          await api(`/api/books/${editing.id}`, { method: 'PUT', body: payload });
          showToast('Book updated');
        } else {
          await api('/api/books', { method: 'POST', body: payload });
          showToast('Book added');
        }
        closeFormModal();
        renderBooks();
      } catch (err) {
        showToast(err.message, 'error');
      }
    });
  }

  async function renderBooks() {
    let books = [];
    let total = 0;
    try {
      const params = new URLSearchParams();
      if (state.booksQuery) params.set('q', state.booksQuery);
      if (state.booksFilter && state.booksFilter !== 'all') params.set('filter', state.booksFilter);
      params.set('limit', String(PAGE_SIZE));
      params.set('offset', String(state.booksPage * PAGE_SIZE));
      const res = await api(`/api/books?${params.toString()}`);
      books = res.items || [];
      total = res.total || 0;
    } catch (err) {
      showToast(err.message, 'error');
    }

    const totalPages = Math.max(1, Math.ceil(total / PAGE_SIZE));
    const f = state.booksFilter || 'all';
    view.innerHTML = `
      <div class="card">
        <div class="section-head">
          <h3>${t('books')} (${total})</h3>
          <button type="button" class="btn btn-primary btn-sm" id="openAddBookBtn">${t('add_book')}</button>
        </div>
        <div class="segmented tri" style="margin-bottom:0.75rem">
          <button type="button" class="seg-btn book-filter ${f === 'all' ? 'active' : ''}" data-filter="all">${t('filter_all')}</button>
          <button type="button" class="seg-btn book-filter ${f === 'not_returned' ? 'active' : ''}" data-filter="not_returned">${t('filter_not_returned')}</button>
          <button type="button" class="seg-btn book-filter ${f === 'damaged' ? 'active' : ''}" data-filter="damaged">${t('filter_damaged')}</button>
        </div>
        <div class="input-row" style="margin-bottom:0.75rem">
          <input id="bookSearch" type="search" value="${esc(state.booksQuery)}" placeholder="Search..." />
          <button type="button" class="btn btn-ghost" id="bookSearchBtn">${t('search')}</button>
        </div>
        <div>
          ${
            books.length === 0
              ? `<p class="muted small">${t('none')}</p>`
              : books
                  .map(
                    (b) => `
            <div class="list-item">
              <div class="item-top">
                <div class="media-row">
                  ${b.has_photo ? `<img src="${esc(bookPhotoUrl(b))}" loading="lazy" class="thumb-book clickable-photo view-book-photo" data-id="${b.id}" alt="" />` : ''}
                  <div>
                    <div class="item-title">${esc(b.name)}</div>
                    <div class="muted small">${esc(b.writer || '-')} · ${esc(b.edition || '-')} · ${b.year || '-'} · ${b.pages || '-'}p</div>
                    <div class="mono muted">ID #${b.id} · UUID: ${esc(b.uuid)}</div>
                  </div>
                </div>
                <div style="display:flex;flex-direction:column;align-items:flex-end;gap:0.25rem">
                  <span class="badge ${b.is_borrowed ? 'badge-warn' : 'badge-ok'}">${b.is_borrowed ? t('borrowed') : t('available')}</span>
                  ${b.is_borrowed && b.borrowed_days != null ? `<span class="badge badge-info">${b.borrowed_days} ${t('days_out')}</span>` : ''}
                  ${b.is_damaged ? `<span class="badge badge-danger">${t('damaged_cond')}</span>` : ''}
                </div>
              </div>
              <div class="actions-row">
                <a href="#/books/${b.id}" class="btn btn-ghost btn-sm">${t('analysis')}</a>
                <button type="button" class="btn btn-secondary btn-sm replace-book-qr" data-id="${b.id}">${t('replace_qr')}</button>
                <button type="button" class="btn btn-ghost btn-sm edit-book" data-id="${b.id}">${t('edit')}</button>
                <button type="button" class="btn btn-danger btn-sm del-book" data-id="${b.id}">${t('delete')}</button>
              </div>
            </div>`
                  )
                  .join('')
          }
        </div>
        ${
          total > PAGE_SIZE
            ? `<div class="pagination-bar">
                 <button type="button" class="btn btn-ghost btn-sm" id="booksPrevBtn" ${state.booksPage <= 0 ? 'disabled' : ''}>${t('prev')}</button>
                 <span class="muted small">${state.booksPage + 1} / ${totalPages}</span>
                 <button type="button" class="btn btn-ghost btn-sm" id="booksNextBtn" ${state.booksPage + 1 >= totalPages ? 'disabled' : ''}>${t('next')}</button>
               </div>`
            : ''
        }
      </div>
    `;

    $('#openAddBookBtn').addEventListener('click', () => openBookModal(null));

    view.querySelectorAll('.book-filter').forEach((btn) => {
      btn.addEventListener('click', () => {
        state.booksFilter = btn.dataset.filter;
        state.booksPage = 0;
        renderBooks();
      });
    });

    $('#bookSearchBtn').addEventListener('click', () => {
      state.booksQuery = $('#bookSearch').value.trim();
      state.booksPage = 0;
      renderBooks();
    });
    $('#bookSearch').addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        $('#bookSearchBtn').click();
      }
    });

    if ($('#booksPrevBtn')) {
      $('#booksPrevBtn').addEventListener('click', () => {
        if (state.booksPage > 0) {
          state.booksPage -= 1;
          renderBooks();
        }
      });
    }
    if ($('#booksNextBtn')) {
      $('#booksNextBtn').addEventListener('click', () => {
        if (state.booksPage + 1 < totalPages) {
          state.booksPage += 1;
          renderBooks();
        }
      });
    }

    view.querySelectorAll('.view-book-photo').forEach((img) => {
      img.addEventListener('click', () => {
        const b = books.find((item) => item.id === Number(img.dataset.id));
        if (b) showBookDetailModal(b);
      });
    });

    view.querySelectorAll('.edit-book').forEach((btn) => {
      btn.addEventListener('click', async () => {
        try {
          const fullBook = await api(`/api/books/${btn.dataset.id}`);
          openBookModal(fullBook);
        } catch (err) {
          showToast(err.message, 'error');
        }
      });
    });

    view.querySelectorAll('.replace-book-qr').forEach((btn) => {
      btn.addEventListener('click', () => {
        openScanner(t('replace_qr'), async (newUuid) => {
          try {
            await api(`/api/books/${btn.dataset.id}/uuid`, {
              method: 'PATCH',
              body: { uuid: newUuid },
            });
            showToast('Book QR UUID replaced');
            renderBooks();
          } catch (err) {
            showToast(err.message, 'error');
          }
        });
      });
    });

    view.querySelectorAll('.del-book').forEach((btn) => {
      btn.addEventListener('click', async () => {
        if (!confirm('Delete this book and its history?')) return;
        try {
          await api(`/api/books/${btn.dataset.id}`, { method: 'DELETE' });
          showToast('Book deleted');
          renderBooks();
        } catch (err) {
          showToast(err.message, 'error');
        }
      });
    });
  }

  // 4. USERS
  function openUserModal(editing) {
    openFormModal(
      editing ? t('edit_user') : t('add_user_title'),
      `
        <form id="userForm">
          <div class="field">
            <label>${t('qr_uuid_rep')}</label>
            <div class="input-row">
              <input id="uUuid" type="text" required value="${esc(editing ? editing.uuid : '')}" placeholder="UUID..." />
              <button type="button" class="btn btn-secondary" id="scanUserUuid">📷 ${t('scan')}</button>
            </div>
          </div>
          <div class="field">
            <label>${t('user_name')}</label>
            <input id="uName" type="text" required value="${esc(editing ? editing.name : '')}" />
          </div>
          <div class="grid-2">
            <div class="field">
              <label>${t('position')}</label>
              <input id="uPos" type="text" value="${esc(editing ? editing.position : '')}" />
            </div>
            <div class="field">
              <label>${t('department')}</label>
              <input id="uDept" type="text" value="${esc(editing ? editing.department : '')}" />
            </div>
          </div>
          <div class="grid-2">
            <div class="field">
              <label>${t('phone')}</label>
              <input id="uPhone" type="tel" value="${esc(editing ? editing.phone : '')}" />
            </div>
            <div class="field">
              <label>${t('user_status')}</label>
              <select id="uActive">
                <option value="1" ${!editing || editing.is_active ? 'selected' : ''}>${t('active_status')}</option>
                <option value="0" ${editing && !editing.is_active ? 'selected' : ''}>${t('inactive_status')}</option>
              </select>
            </div>
          </div>
          <div class="field">
            <label>${t('address')}</label>
            <input id="uAddr" type="text" value="${esc(editing ? editing.address : '')}" />
          </div>
          <div class="field">
            <label>${t('user_photo')}</label>
            <input id="uPhotoCamInput" type="file" accept="image/*" capture="user" hidden />
            <input id="uPhotoFileInput" type="file" accept="image/*" hidden />
            <div class="actions-row" style="margin-top:0">
              <button type="button" class="btn btn-secondary btn-sm" id="uPhotoCamBtn">📷 ${t('camera')}</button>
              <button type="button" class="btn btn-ghost btn-sm" id="uPhotoFileBtn">📁 ${t('choose_file')}</button>
              <button type="button" class="btn btn-danger btn-sm" id="uPhotoClearBtn" hidden>${t('remove_photo')}</button>
            </div>
            <div id="uPhotoPreview" class="photo-preview-wrap"></div>
          </div>
          <button type="submit" class="btn btn-primary btn-block">${editing ? t('save_user') : t('add_user')}</button>
        </form>
      `
    );

    const getUserPhoto = setupPhotoPicker('uPhoto', editing ? editing.photo : '', 480);

    $('#scanUserUuid').addEventListener('click', () => {
      openScanner(t('user_qr_uuid'), (val) => {
        $('#uUuid').value = val;
      });
    });

    $('#userForm').addEventListener('submit', async (e) => {
      e.preventDefault();
      const payload = {
        uuid: $('#uUuid').value.trim(),
        name: $('#uName').value.trim(),
        position: $('#uPos').value.trim(),
        department: $('#uDept').value.trim(),
        phone: $('#uPhone').value.trim(),
        address: $('#uAddr').value.trim(),
        photo: getUserPhoto(),
        is_active: $('#uActive').value === '1',
      };
      try {
        if (editing) {
          await api(`/api/users/${editing.id}`, { method: 'PUT', body: payload });
          showToast('User updated');
        } else {
          await api('/api/users', { method: 'POST', body: payload });
          showToast('User added');
        }
        closeFormModal();
        renderUsers();
      } catch (err) {
        showToast(err.message, 'error');
      }
    });
  }

  async function renderUsers() {
    let users = [];
    let total = 0;
    try {
      const params = new URLSearchParams();
      if (state.usersQuery) params.set('q', state.usersQuery);
      params.set('limit', String(PAGE_SIZE));
      params.set('offset', String(state.usersPage * PAGE_SIZE));
      const res = await api(`/api/users?${params.toString()}`);
      users = res.items || [];
      total = res.total || 0;
    } catch (err) {
      showToast(err.message, 'error');
    }

    const totalPages = Math.max(1, Math.ceil(total / PAGE_SIZE));
    view.innerHTML = `
      <div class="card">
        <div class="section-head">
          <h3>${t('users')} (${total})</h3>
          <button type="button" class="btn btn-primary btn-sm" id="openAddUserBtn">${t('add_user')}</button>
        </div>
        <div class="input-row" style="margin-bottom:0.75rem">
          <input id="userSearch" type="search" value="${esc(state.usersQuery)}" placeholder="Search..." />
          <button type="button" class="btn btn-ghost" id="userSearchBtn">${t('search')}</button>
        </div>
        <div>
          ${
            users.length === 0
              ? `<p class="muted small">${t('none')}</p>`
              : users
                  .map(
                    (u) => `
            <div class="list-item">
              <div class="item-top">
                <div class="media-row">
                  ${u.has_photo ? `<img src="${esc(userPhotoUrl(u))}" loading="lazy" class="thumb-user clickable-photo view-user-photo" data-id="${u.id}" alt="" />` : ''}
                  <div>
                    <div class="item-title">${esc(u.name)}</div>
                    <div class="muted small">${esc(u.position || '-')} · ${esc(u.department || '-')} · ${esc(u.phone || '-')}</div>
                    <div class="muted small">${esc(u.address || '')}</div>
                    <div class="mono muted">ID #${u.id} · UUID: ${esc(u.uuid)}</div>
                  </div>
                </div>
                <div style="display:flex;flex-direction:column;align-items:flex-end;gap:0.25rem">
                  <span class="badge ${u.is_active ? 'badge-ok' : 'badge-danger'}">${u.is_active ? t('active_status') : t('inactive_status')}</span>
                  <span class="badge badge-info">${u.active_borrows} ${t('borrowed')}</span>
                </div>
              </div>
              <div class="actions-row">
                <a href="#/users/${u.id}" class="btn btn-ghost btn-sm">${t('analysis')}</a>
                <button type="button" class="btn btn-secondary btn-sm replace-user-qr" data-id="${u.id}">${t('replace_qr')}</button>
                <button type="button" class="btn btn-ghost btn-sm edit-user" data-id="${u.id}">${t('edit')}</button>
                <button type="button" class="btn btn-danger btn-sm del-user" data-id="${u.id}">${t('delete')}</button>
              </div>
            </div>`
                  )
                  .join('')
          }
        </div>
        ${
          total > PAGE_SIZE
            ? `<div class="pagination-bar">
                 <button type="button" class="btn btn-ghost btn-sm" id="usersPrevBtn" ${state.usersPage <= 0 ? 'disabled' : ''}>${t('prev')}</button>
                 <span class="muted small">${state.usersPage + 1} / ${totalPages}</span>
                 <button type="button" class="btn btn-ghost btn-sm" id="usersNextBtn" ${state.usersPage + 1 >= totalPages ? 'disabled' : ''}>${t('next')}</button>
               </div>`
            : ''
        }
      </div>
    `;

    $('#openAddUserBtn').addEventListener('click', () => openUserModal(null));

    $('#userSearchBtn').addEventListener('click', () => {
      state.usersQuery = $('#userSearch').value.trim();
      state.usersPage = 0;
      renderUsers();
    });
    $('#userSearch').addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        $('#userSearchBtn').click();
      }
    });

    if ($('#usersPrevBtn')) {
      $('#usersPrevBtn').addEventListener('click', () => {
        if (state.usersPage > 0) {
          state.usersPage -= 1;
          renderUsers();
        }
      });
    }
    if ($('#usersNextBtn')) {
      $('#usersNextBtn').addEventListener('click', () => {
        if (state.usersPage + 1 < totalPages) {
          state.usersPage += 1;
          renderUsers();
        }
      });
    }

    view.querySelectorAll('.view-user-photo').forEach((img) => {
      img.addEventListener('click', () => {
        const u = users.find((item) => item.id === Number(img.dataset.id));
        if (u) showUserDetailModal(u);
      });
    });

    view.querySelectorAll('.edit-user').forEach((btn) => {
      btn.addEventListener('click', async () => {
        try {
          const fullUser = await api(`/api/users/${btn.dataset.id}`);
          openUserModal(fullUser);
        } catch (err) {
          showToast(err.message, 'error');
        }
      });
    });

    view.querySelectorAll('.replace-user-qr').forEach((btn) => {
      btn.addEventListener('click', () => {
        openScanner(t('replace_qr'), async (newUuid) => {
          try {
            await api(`/api/users/${btn.dataset.id}/uuid`, {
              method: 'PATCH',
              body: { uuid: newUuid },
            });
            showToast('User QR UUID replaced');
            renderUsers();
          } catch (err) {
            showToast(err.message, 'error');
          }
        });
      });
    });

    view.querySelectorAll('.del-user').forEach((btn) => {
      btn.addEventListener('click', async () => {
        if (!confirm('Delete this user and their history?')) return;
        try {
          await api(`/api/users/${btn.dataset.id}`, { method: 'DELETE' });
          showToast('User deleted');
          renderUsers();
        } catch (err) {
          showToast(err.message, 'error');
        }
      });
    });
  }

  // 5. ANALYSIS (Summary, Per User, Per Book)
  async function renderAnalysis() {
    const tab = state.analysisTab;
    view.innerHTML = `
      <div class="segmented tri">
        <button type="button" class="seg-btn ${tab === 'summary' ? 'active' : ''}" data-tab="summary">${t('summary')}</button>
        <button type="button" class="seg-btn ${tab === 'users' ? 'active' : ''}" data-tab="users">${t('per_user')}</button>
        <button type="button" class="seg-btn ${tab === 'books' ? 'active' : ''}" data-tab="books">${t('per_book')}</button>
      </div>
      <div id="analysisBody"><div class="card muted small">...</div></div>
    `;

    view.querySelectorAll('.seg-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        state.analysisTab = btn.dataset.tab;
        renderAnalysis();
      });
    });

    const body = $('#analysisBody');
    try {
      if (tab === 'summary') {
        const s = await api('/api/analysis/summary');
        body.innerHTML = `
          <div class="stats-grid">
            <div class="stat-card"><div class="stat-val">${s.total_books}</div><div class="stat-label">${t('books')}</div></div>
            <div class="stat-card"><div class="stat-val">${s.total_users}</div><div class="stat-label">${t('users')}</div></div>
            <div class="stat-card"><div class="stat-val">${s.total_borrows}</div><div class="stat-label">${t('borrows')}</div></div>
            <div class="stat-card"><div class="stat-val">${s.total_returns}</div><div class="stat-label">${t('returns')}</div></div>
            <div class="stat-card"><div class="stat-val">${s.currently_borrowed}</div><div class="stat-label">${t('active')}</div></div>
          </div>

          <div class="card">
            <button type="button" class="btn btn-secondary btn-block" id="downloadBackupBtn">⬇ ${t('download_backup')}</button>
          </div>

          <div class="card">
            <h3>${t('active_borrows')} (${s.active_borrows.length})</h3>
            ${
              s.active_borrows.length === 0
                ? `<p class="muted small">${t('all_returned')}</p>`
                : s.active_borrows
                    .map(
                      (a) => `
              <div class="list-item">
                <div class="item-title"><a href="#/books/${a.book_id}">${esc(a.book_name)}</a></div>
                <div class="muted small">${t('user')}: <a href="#/users/${a.user_id}">${esc(a.user_name)}</a> (${esc(a.department || '-')}) · ${esc(a.borrowed_at)}</div>
              </div>`
                    )
                    .join('')
            }
          </div>

          <div class="card">
            <h3>${t('recent_activity')}</h3>
            ${
              s.recent_activity.length === 0
                ? `<p class="muted small">${t('no_activity')}</p>`
                : s.recent_activity
                    .map(
                      (act) => `
              <div class="list-item activity-item">
                <div class="muted small mono">${esc(act.timestamp)}</div>
                <div><span class="badge ${act.kind === 'borrow' ? 'badge-warn' : 'badge-ok'}">${act.kind === 'borrow' ? t('borrow_tab') : t('return_tab')}</span></div>
                <div class="item-title">${esc(act.book_name)}</div>
                <div class="muted small">${esc(act.user_name)}</div>
              </div>`
                    )
                    .join('')
            }
          </div>
        `;
        $('#downloadBackupBtn').addEventListener('click', async () => {
          try {
            const res = await fetch('/api/backup', { credentials: 'same-origin' });
            if (!res.ok) {
              if (res.status === 401) {
                state.user = null;
                location.hash = '#/login';
              }
              throw new Error(`Backup failed (${res.status})`);
            }
            const blob = await res.blob();
            const url = URL.createObjectURL(blob);
            const a = document.createElement('a');
            const stamp = new Date().toISOString().slice(0, 10);
            a.href = url;
            a.download = `library-backup-${stamp}.db`;
            document.body.appendChild(a);
            a.click();
            a.remove();
            URL.revokeObjectURL(url);
            showToast('Backup downloaded');
          } catch (err) {
            showToast(err.message, 'error');
          }
        });
      } else if (tab === 'users') {
        const rows = await api('/api/analysis/users');
        body.innerHTML = `
          <div class="card">
            <h3>${t('analysis_by_user')} (${rows.length})</h3>
            ${
              rows.length === 0
                ? `<p class="muted small">${t('none')}</p>`
                : rows
                    .map(
                      (u) => `
              <div class="list-item">
                <div class="item-top">
                  <div>
                    <div class="item-title"><a href="#/users/${u.user_id}">${esc(u.name)}</a></div>
                    <div class="muted small">${esc(u.position || '-')} · ${esc(u.department || '-')}</div>
                    <div class="small">${t('borrows')}: <strong>${u.borrow_count}</strong> · ${t('returns')}: <strong>${u.return_count}</strong> · ${t('active')}: <strong>${u.currently_borrowed}</strong></div>
                  </div>
                  <a href="#/users/${u.user_id}" class="btn btn-ghost btn-sm">${t('details')}</a>
                </div>
              </div>`
                    )
                    .join('')
            }
          </div>
        `;
      } else {
        const rows = await api('/api/analysis/books');
        body.innerHTML = `
          <div class="card">
            <h3>${t('analysis_by_book')} (${rows.length})</h3>
            ${
              rows.length === 0
                ? `<p class="muted small">${t('none')}</p>`
                : rows
                    .map(
                      (b) => `
              <div class="list-item">
                <div class="item-top">
                  <div>
                    <div class="item-title"><a href="#/books/${b.book_id}">${esc(b.name)}</a></div>
                    <div class="muted small">${esc(b.writer || '-')}</div>
                    <div class="small">${t('borrows')}: <strong>${b.borrow_count}</strong> · ${t('returns')}: <strong>${b.return_count}</strong></div>
                  </div>
                  <div style="display:flex;flex-direction:column;align-items:flex-end;gap:0.35rem">
                    <span class="badge ${b.is_borrowed ? 'badge-warn' : 'badge-ok'}">${b.is_borrowed ? t('borrowed') : t('available')}</span>
                    <a href="#/books/${b.book_id}" class="btn btn-ghost btn-sm">${t('details')}</a>
                  </div>
                </div>
              </div>`
                    )
                    .join('')
            }
          </div>
        `;
      }
    } catch (err) {
      body.innerHTML = `<div class="card muted small">${esc(err.message)}</div>`;
    }
  }

  async function renderUserDetail(id) {
    try {
      const d = await api(`/api/analysis/users/${id}`);
      const u = d.user;
      const backHref = state.userDetailBack || '#/users';
      view.innerHTML = `
        <div class="card">
          <div class="section-head">
            <h3>${esc(u.name)}</h3>
            <a href="${backHref}" class="btn btn-ghost btn-sm">${t('back')}</a>
          </div>
          <div class="media-row">
            ${u.photo ? `<img src="${esc(u.photo)}" class="thumb-user clickable-photo" id="detailUserPhoto" alt="" />` : ''}
            <div>
              <div class="muted small">${esc(u.position || '-')} · ${esc(u.department || '-')} · ${esc(u.phone || '-')}</div>
              <div class="muted small">${esc(u.address || '')}</div>
              <div class="mono muted" style="margin-top:0.3rem">ID #${u.id} · UUID: ${esc(u.uuid)}</div>
              <div style="margin-top:0.35rem"><span class="badge ${u.is_active ? 'badge-ok' : 'badge-danger'}">${u.is_active ? t('active_status') : t('inactive_status')}</span></div>
            </div>
          </div>
        </div>
        <div class="stats-grid" style="grid-template-columns:repeat(3,1fr)">
          <div class="stat-card"><div class="stat-val">${d.borrow_count}</div><div class="stat-label">${t('borrows')}</div></div>
          <div class="stat-card"><div class="stat-val">${d.return_count}</div><div class="stat-label">${t('returns')}</div></div>
          <div class="stat-card"><div class="stat-val">${d.currently_borrowed_count}</div><div class="stat-label">${t('active')}</div></div>
        </div>
        <div class="card">
          <h3>${t('currently_holding')}</h3>
          ${
            d.current_books.length === 0
              ? `<p class="muted small">${t('none')}</p>`
              : d.current_books
                  .map((b) => `<div class="list-item"><a href="#/books/${b.book_id}">${esc(b.book_name)}</a> <span class="muted small">(${esc(b.borrowed_at)})</span></div>`)
                  .join('')
          }
        </div>
        <div class="card">
          <h3>${t('history')}</h3>
          ${
            d.history.length === 0
              ? `<p class="muted small">${t('no_history')}</p>`
              : d.history
                  .map(
                    (h) => `
            <div class="list-item">
              <span class="badge ${h.kind === 'borrow' ? 'badge-warn' : 'badge-ok'}">${h.kind === 'borrow' ? t('borrow_tab') : t('return_tab')}</span>
              <strong>${esc(h.book_name)}</strong>
              <span class="muted small mono">${esc(h.timestamp)}</span>
            </div>`
                  )
                  .join('')
          }
        </div>
      `;
      if ($('#detailUserPhoto')) {
        $('#detailUserPhoto').addEventListener('click', () => showUserDetailModal(u));
      }
    } catch (err) {
      view.innerHTML = `<div class="card">${esc(err.message)}</div>`;
    }
  }

  async function renderBookDetail(id) {
    try {
      const d = await api(`/api/analysis/books/${id}`);
      const b = d.book;
      const backHref = state.bookDetailBack || '#/books';
      view.innerHTML = `
        <div class="card">
          <div class="section-head">
            <h3>${esc(b.name)}</h3>
            <a href="${backHref}" class="btn btn-ghost btn-sm">${t('back')}</a>
          </div>
          <div class="media-row">
            ${b.cover_photo ? `<img src="${esc(b.cover_photo)}" class="thumb-book clickable-photo" id="detailBookPhoto" alt="" />` : ''}
            <div>
              <div class="muted small">${esc(b.writer || '-')} · ${esc(b.edition || '-')} · ${b.year || '-'} · ${b.pages || '-'}p</div>
              <div class="mono muted" style="margin-top:0.3rem">ID #${b.id} · UUID: ${esc(b.uuid)}</div>
              <div style="margin-top:0.35rem"><span class="badge ${b.is_damaged ? 'badge-danger' : 'badge-ok'}">${b.is_damaged ? t('damaged_cond') : t('good_cond')}</span></div>
            </div>
          </div>
        </div>
        <div class="stats-grid" style="grid-template-columns:repeat(3,1fr)">
          <div class="stat-card"><div class="stat-val">${d.borrow_count}</div><div class="stat-label">${t('borrows')}</div></div>
          <div class="stat-card"><div class="stat-val">${d.return_count}</div><div class="stat-label">${t('returns')}</div></div>
          <div class="stat-card"><div class="stat-val">${d.current_holder ? t('out') : t('in_lib')}</div><div class="stat-label">${t('status')}</div></div>
        </div>
        ${
          d.current_holder
            ? `<div class="card"><h3>${t('current_holder')}</h3><p><a href="#/users/${d.current_holder.user_id}">${esc(d.current_holder.user_name)}</a> (${esc(d.current_holder.department || '-')}) · ${esc(d.current_holder.borrowed_at)}</p></div>`
            : ''
        }
        <div class="card">
          <h3>${t('history')}</h3>
          ${
            d.history.length === 0
              ? `<p class="muted small">${t('no_history')}</p>`
              : d.history
                  .map(
                    (h) => `
            <div class="list-item">
              <span class="badge ${h.kind === 'borrow' ? 'badge-warn' : 'badge-ok'}">${h.kind === 'borrow' ? t('borrow_tab') : t('return_tab')}</span>
              <strong>${esc(h.user_name)}</strong>
              <span class="muted small mono">${esc(h.timestamp)}</span>
            </div>`
                  )
                  .join('')
          }
        </div>
      `;
      if ($('#detailBookPhoto')) {
        $('#detailBookPhoto').addEventListener('click', () => showBookDetailModal(b));
      }
    } catch (err) {
      view.innerHTML = `<div class="card">${esc(err.message)}</div>`;
    }
  }

  route();
})();
