import { ask_access, bring_from_browser, folder_access, forget_folder, pick_folder, save_folder, saved_folder } from "./plugin_folder.js";

const place = document.getElementById("place");
const allow = document.getElementById("allow");
const pick = document.getElementById("pick");
const forget = document.getElementById("forget");

const steps = document.getElementById("steps");
let is_new = false;
let is_filled = false;

const show = async () => {
    const folder = await saved_folder();
    const is_open = folder && (await folder_access(folder)) === "granted";
    allow.hidden = !folder || is_open;
    forget.hidden = !folder;
    steps.hidden = !(is_open && is_new);
    pick.textContent = folder ? "Use another folder" : "Use a folder";
    if (!folder) {
        place.textContent = "In this browser. Nothing to set up.";
    } else if (is_open) {
        const filled = is_filled ? " The plugins you had in the browser, and their settings, were copied there." : "";
        place.textContent = `In the folder "${folder.name}".${filled} Reload the hotel to use it.`;
    } else {
        place.textContent = `Chrome needs your permission to open the folder "${folder.name}". Press Allow access and choose "Allow on every visit". Until then, the plugins kept in the browser are used.`;
    }
};

const on_click = (button, work) =>
    button.addEventListener("click", async () => {
        try {
            await work();
            await show();
        } catch (err) {
            if (err.name !== "AbortError") place.textContent = `That did not work: ${err.message}`;
        }
    });

const fill = async (folder) => {
    is_filled = (await folder_access(folder)) === "granted" && (await bring_from_browser(folder));
};

on_click(pick, async () => {
    const folder = await pick_folder();
    await save_folder(folder);
    is_new = true;
    await fill(folder);
});
on_click(allow, async () => {
    const folder = await saved_folder();
    await ask_access(folder);
    is_new = false;
    await fill(folder);
});
on_click(forget, forget_folder);

show().catch((err) => {
    place.textContent = `The place cannot be read: ${err.message}`;
});
