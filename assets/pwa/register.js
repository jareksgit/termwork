if ("serviceWorker" in navigator) {
    const workerUrl = new URL("sw.js", document.currentScript.src);
    navigator.serviceWorker.register(workerUrl, { updateViaCache: "none" })
        .then(registration => {
            if (registration.active && navigator.onLine) {
                // A failed update leaves the current release available.
                registration.update().catch(() => {});
            }
        })
        .catch(error => {
            console.error("Termwork konnte den Offline-Start nicht einrichten.", error);
        });
}
