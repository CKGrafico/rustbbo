const db_name = "plugins";
const store_name = "places";
const folder_key = "folder";
const mode = { mode: "readwrite" };

const settled = (request) =>
    new Promise((resolve, reject) => {
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
    });

const with_store = async (access, work) => {
    const opening = indexedDB.open(db_name, 1);
    opening.onupgradeneeded = () => opening.result.createObjectStore(store_name);
    const db = await settled(opening);
    try {
        return await settled(work(db.transaction(store_name, access).objectStore(store_name)));
    } finally {
        db.close();
    }
};

export const saved_folder = () => with_store("readonly", (store) => store.get(folder_key));
export const save_folder = (folder) => with_store("readwrite", (store) => store.put(folder, folder_key));
export const forget_folder = () => with_store("readwrite", (store) => store.delete(folder_key));
export const folder_access = (folder) => folder.queryPermission(mode);
export const ask_access = (folder) => folder.requestPermission(mode);
export const pick_folder = () => window.showDirectoryPicker({ id: "plugins", ...mode });

const browser_place = ["browser", "plugins"];
const plugin_file = /\.plugin$/i;
const unfinished_file = /\.part$/i;

const has_plugins = async (folder) => {
    for await (const name of folder.keys()) if (plugin_file.test(name)) return true;
    return false;
};

const copy_folder = async (from, to) => {
    for await (const entry of from.values()) {
        if (unfinished_file.test(entry.name)) continue;
        if (entry.kind === "directory") {
            await copy_folder(entry, await to.getDirectoryHandle(entry.name, { create: true }));
            continue;
        }
        const copy = await (await to.getFileHandle(entry.name, { create: true })).createWritable();
        await copy.write(await entry.getFile());
        await copy.close();
    }
};

export const bring_from_browser = async (folder) => {
    let from = await navigator.storage.getDirectory();
    try {
        for (const name of browser_place) from = await from.getDirectoryHandle(name);
    } catch (err) {
        if (err.name === "NotFoundError") return false;
        throw err;
    }
    if ((await has_plugins(folder)) || !(await has_plugins(from))) return false;
    await copy_folder(from, folder);
    return true;
};
