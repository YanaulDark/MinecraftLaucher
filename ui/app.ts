declare global {
    interface Window {
        __TAURI__: {
            core: {
                invoke<T = unknown>(cmd: string, args?: Record<string, unknown>): Promise<T>;
            };
        };
    }
}

interface InstanceInfo {
    name: string;
    loader: string;
    mc_version: string;
    loader_version: string;
}

const launchBtn = document.getElementById('launch-btn') as HTMLButtonElement;
const statusEl = document.getElementById('status') as HTMLPreElement;
const instanceSelect = document.getElementById('instance-select') as HTMLSelectElement;
const newInstanceField = document.getElementById('new-instance-field') as HTMLDivElement;
const newInstanceName = document.getElementById('new-instance-name') as HTMLInputElement;
const mcVersionField = document.getElementById('mc-version-field') as HTMLDivElement;
const mcVersionSelect = document.getElementById('mc-version') as HTMLSelectElement;
const loaderField = document.getElementById('loader-field') as HTMLDivElement;
const loaderSelect = document.getElementById('loader') as HTMLSelectElement;
const loaderVersionField = document.getElementById('loader-version-field') as HTMLDivElement;
const loaderVersionSelect = document.getElementById('loader-version') as HTMLSelectElement;
const usernameInput = document.getElementById('username') as HTMLInputElement;

function setStatus(text: string): void {
    statusEl.textContent = text;
}

async function refreshInstances(): Promise<void> {
    try {
        const instances = await window.__TAURI__.core.invoke<InstanceInfo[]>('list_instances');
        instanceSelect.innerHTML = '<option value="">-- Создать новый --</option>';
        for (const inst of instances) {
            const opt = document.createElement('option');
            opt.value = JSON.stringify(inst);
            opt.textContent = `${inst.name} (${inst.loader} ${inst.mc_version})`;
            instanceSelect.appendChild(opt);
        }
    } catch (err) {
        console.error('list_instances failed', err);
    }
}

async function loadUsername(): Promise<void> {
    try {
        const name = await window.__TAURI__.core.invoke<string>('load_username');
        if (name) usernameInput.value = name;
    } catch (err) {
        console.error('load_username failed', err);
    }
}

async function loadMinecraftVersions(): Promise<void> {
    mcVersionSelect.innerHTML = '<option>Загрузка...</option>';
    try {
        const versions = await window.__TAURI__.core.invoke<string[]>('fetch_minecraft_versions');
        mcVersionSelect.innerHTML = versions
            .map(v => `<option value="${v}">${v}</option>`)
            .join('');
    } catch (err) {
        mcVersionSelect.innerHTML = '<option value="">Ошибка загрузки</option>';
        console.error('fetch_minecraft_versions failed', err);
    }
}

async function loadLoaderVersions(loader: string): Promise<void> {
    if (loader === 'vanilla') {
        loaderVersionField.style.display = 'none';
        loaderVersionSelect.innerHTML = '';
        return;
    }
    loaderVersionField.style.display = 'block';
    loaderVersionSelect.innerHTML = '<option>Загрузка...</option>';
    try {
        const versions = await window.__TAURI__.core.invoke<string[]>('fetch_loader_versions', { loader });
        loaderVersionSelect.innerHTML = versions
            .map(v => `<option value="${v}">${v}</option>`)
            .join('');
    } catch (err) {
        loaderVersionSelect.innerHTML = '<option value="">Ошибка загрузки</option>';
        console.error('fetch_loader_versions failed', err);
    }
}

function updateVisibility(): void {
    const existing = instanceSelect.value !== '';
    newInstanceField.style.display = existing ? 'none' : 'block';
    mcVersionField.style.display = existing ? 'none' : 'block';
    loaderField.style.display = existing ? 'none' : 'block';
    if (existing) {
        loaderVersionField.style.display = 'none';
    } else {
        loadLoaderVersions(loaderSelect.value);
    }
}

instanceSelect.addEventListener('change', updateVisibility);
loaderSelect.addEventListener('change', () => {
    if (instanceSelect.value === '') {
        loadLoaderVersions(loaderSelect.value);
    }
});

usernameInput.addEventListener('change', async () => {
    const username = usernameInput.value.trim();
    if (username) {
        try {
            await window.__TAURI__.core.invoke('save_username', { username });
        } catch (err) {
            console.error('save_username failed', err);
        }
    }
});

launchBtn.addEventListener('click', async () => {
    const username = usernameInput.value.trim();
    if (!username) {
        setStatus('Укажите никнейм');
        return;
    }

    let instanceName: string;
    let loader: string;
    let loaderVersion: string;
    let mcVersion: string;

    if (instanceSelect.value) {
        const inst = JSON.parse(instanceSelect.value) as InstanceInfo;
        instanceName = inst.name;
        loader = inst.loader;
        loaderVersion = inst.loader_version || '';
        mcVersion = inst.mc_version;
    } else {
        instanceName = newInstanceName.value.trim();
        loader = loaderSelect.value;
        loaderVersion = loader === 'vanilla' ? '' : loaderVersionSelect.value;
        mcVersion = mcVersionSelect.value;

        if (!instanceName) {
            setStatus('Укажите имя нового экземпляра');
            return;
        }
        if (!mcVersion) {
            setStatus('Выберите версию Minecraft');
            return;
        }
        if (loader !== 'vanilla' && !loaderVersion) {
            setStatus(`Выберите версию загрузчика ${loader}`);
            return;
        }
    }

    launchBtn.disabled = true;
    setStatus(`Запуск ${instanceName}...`);

    try {
        const result = await window.__TAURI__.core.invoke<string>('launch_instance', {
            instanceName,
            loader,
            loaderVersion,
            mcVersion,
            username,
        });
        setStatus(result);
        await refreshInstances();
    } catch (err) {
        const message = err instanceof Error ? err.message : String(err);
        setStatus('Ошибка: ' + message);
    } finally {
        launchBtn.disabled = false;
    }
});

// Инициализация
refreshInstances();
loadUsername();
loadMinecraftVersions();
loadLoaderVersions(loaderSelect.value);
