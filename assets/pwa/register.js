if ("serviceWorker" in navigator) {
    navigator.serviceWorker.register("/sw.js", { updateViaCache: "none" })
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
