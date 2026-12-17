if (!control) return;

const segments = control.querySelector(".SegmentControl__segments");
if (!segments) return;

let lastWidth;
let frame = null;

function disconnect() {
    resizeObserver.disconnect();
    contentObserver.disconnect();
    if (frame !== null) cancelAnimationFrame(frame);
}

function updateLayout() {
    frame = null;
    if (!control.isConnected) {
        disconnect();
        return;
    }
    if (!control.clientWidth) return;

    // Measure the actual labels in a single row, including their spacing and padding.
    segments.dataset.layout = "inline";
    if (segments.scrollWidth > segments.clientWidth) {
        segments.dataset.layout = "grid";
    }
}

function scheduleLayout() {
    if (frame === null) frame = requestAnimationFrame(updateLayout);
}

const resizeObserver = new ResizeObserver(([entry]) => {
    if (!control.isConnected) {
        disconnect();
        return;
    }
    if (entry.contentRect.width !== lastWidth) {
        lastWidth = entry.contentRect.width;
        scheduleLayout();
    }
});

const contentObserver = new MutationObserver(scheduleLayout);
resizeObserver.observe(control);
contentObserver.observe(segments, {
    childList: true,
    characterData: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["class", "style", "width", "height"],
});
document.fonts?.ready.then(scheduleLayout);
updateLayout();
