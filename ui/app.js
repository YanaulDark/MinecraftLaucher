const launchBtn = document.getElementById('launch-btn');
const statusEl = document.getElementById('status');

function setStatus(text) {
    statusEl.textContent = text;
}

const loaderSelect = document.getElementById('loader');
const loaderVersionField = document.getElementById('loader-version-field');

function updateLoaderVersionVisibility() {
    const isVanilla = loaderSelect.value === 'vanilla';
    loaderVersionField.style.display = isVanilla ? 'none' : 'block';
}

loaderSelect.addEventListener('change', updateLoaderVersionVisibility);
updateLoaderVersionVisibility();

launchBtn.addEventListener('click', async () => {
    const version = document.getElementById('version').value.trim();
    const loader = document.getElementById('loader').value;
    const username = document.getElementById('username').value.trim();
    const loaderVersion = document.getElementById('loader-version').value.trim();

    if (!version) {
        setStatus('Укажите версию Minecraft');
        return;
    }
    if (!username) {
        setStatus('Укажите никнейм');
        return;
    }
    if (loader !== 'vanilla' && !loaderVersion) {
        setStatus(`Укажите версию загрузчика ${loader}`);
        return;
    }

    launchBtn.disabled = true;
    setStatus(`Запуск ${loader} ${version}...`);

    try {
        const result = await window.__TAURI__.core.invoke('launch_game', {
            version,
            loader,
            loaderVersion: loader === 'vanilla' ? '' : loaderVersion,
            username,
        });
        setStatus(result);
    } catch (err) {
        setStatus('Ошибка: ' + (err?.message ?? String(err)));
    } finally {
        launchBtn.disabled = false;
    }
});
