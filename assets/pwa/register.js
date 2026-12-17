if ("serviceWorker" in navigator) {
    const script = document.currentScript;
    const workerUrl = new URL("sw.js", script.src);
    const pageRelease = script.dataset.release;
    const workers = navigator.serviceWorker;
    let registration;
    let updateCheck;
    let reloadPending = false;
    let reloading = false;
    let dialogObserver;

    function reloadWhenReady() {
        if (!reloadPending || reloading || document.visibilityState !== "visible") return;

        // An open editor may hold unsaved changes in memory.
        if (document.querySelector("dialog")) {
            if (!dialogObserver) {
                dialogObserver = new MutationObserver(reloadWhenReady);
                dialogObserver.observe(document.getElementById("main"), { childList: true, subtree: true });
            }
            return;
        }

        dialogObserver?.disconnect();
        reloading = true;
        window.location.reload();
    }

    function reportPageRelease() {
        workers.controller?.postMessage({ type: "termwork-page-release", release: pageRelease });
    }

    function checkForUpdate() {
        reportPageRelease();
        reloadWhenReady();

        if (registration && navigator.onLine && !updateCheck) {
            // A failed update leaves the current release available.
            updateCheck = registration.update().catch(() => {}).finally(() => { updateCheck = undefined; });
        }
    }

    workers.addEventListener("message", event => {
        if (event.source !== workers.controller || event.data?.type !== "termwork-active-release") return;
        if (event.data.release !== pageRelease) {
            reloadPending = true;
            reloadWhenReady();
        }
    });
    workers.addEventListener("controllerchange", reportPageRelease);
    document.addEventListener("visibilitychange", () => {
        if (document.visibilityState === "visible") checkForUpdate();
    });
    window.addEventListener("pageshow", checkForUpdate);
    window.addEventListener("focus", checkForUpdate);
    window.addEventListener("online", checkForUpdate);

    workers.register(workerUrl, { updateViaCache: "none" })
        .then(result => {
            registration = result;
            checkForUpdate();
        })
        .catch(error => {
            console.error("Termwork konnte den Offline-Start nicht einrichten.", error);
        });
}
