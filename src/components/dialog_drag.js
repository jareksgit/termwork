if (!dialog) return;

dialog.showModal();

const sheet = dialog.querySelector(".Dialog__sheet");
const grab = dialog.querySelector(".Dialog__grab");

let drag = null;
let suppressClick = false;
let clearDismissOffset;

function clearDismissPosition() {
    clearTimeout(clearDismissOffset);
    dialog.style.removeProperty("--dialog-dismiss-offset");
    dialog.style.removeProperty("--dialog-dismiss-opacity");
}

function resetDrag() {
    drag = null;
    dialog.removeAttribute("data-dragging");
    dialog.style.removeProperty("--dialog-drag-offset");
    dialog.style.removeProperty("--dialog-drag-opacity");
}

function updateDrag(event) {
    const dx = event.clientX - drag.startX;
    const dy = event.clientY - drag.startY;

    if (!drag.axis && Math.max(Math.abs(dx), Math.abs(dy)) >= 8) {
        drag.axis = Math.abs(dy) > Math.abs(dx) ? "vertical" : "horizontal";
        if (drag.axis === "vertical") {
            // End the opening animation permanently before taking over the sheet position.
            dialog.setAttribute("data-opened", "");
            dialog.setAttribute("data-dragging", "");
        }
    }

    if (event.timeStamp > drag.lastTime && event.clientY !== drag.lastY) {
        drag.velocity = (event.clientY - drag.lastY) / (event.timeStamp - drag.lastTime);
        drag.lastY = event.clientY;
        drag.lastTime = event.timeStamp;
    }

    if (drag.axis === "vertical") {
        drag.offset = Math.max(0, dy);
        drag.opacity = Math.max(0, 1 - drag.offset / drag.height);
        dialog.style.setProperty("--dialog-drag-offset", `${drag.offset}px`);
        dialog.style.setProperty("--dialog-drag-opacity", drag.opacity);
    }
}

grab.addEventListener("pointerdown", (event) => {
    if (!event.isPrimary || event.button !== 0 || drag || grab.disabled) return;

    clearDismissPosition();
    suppressClick = false;
    drag = {
        id: event.pointerId,
        startX: event.clientX,
        startY: event.clientY,
        lastY: event.clientY,
        lastTime: event.timeStamp,
        velocity: 0,
        axis: null,
        offset: 0,
        opacity: 1,
        height: sheet.offsetHeight,
    };
    grab.setPointerCapture(event.pointerId);
});

grab.addEventListener("pointermove", (event) => {
    if (drag?.id === event.pointerId) updateDrag(event);
});

grab.addEventListener("pointerup", (event) => {
    if (drag?.id !== event.pointerId) return;
    updateDrag(event);

    suppressClick = drag.axis !== null;
    const distance = Math.min(120, Math.max(64, drag.height * 0.2));
    const isFlick = drag.offset >= 32 && drag.velocity >= 0.6 && event.timeStamp - drag.lastTime < 100;
    const shouldDismiss = drag.axis === "vertical" && (drag.offset >= distance || isFlick);

    if (shouldDismiss) {
        dialog.style.setProperty("--dialog-dismiss-offset", `${drag.offset}px`);
        dialog.style.setProperty("--dialog-dismiss-opacity", drag.opacity);
        // The normal click handler runs the dialog's existing dismissal logic.
        grab.click();
    }

    resetDrag();

    if (shouldDismiss) {
        // A dismiss handler can keep the dialog open (for example during delete confirmation).
        // Clear the starting position once the sheet has had time to return to rest.
        clearDismissOffset = setTimeout(() => {
            if (!dialog.classList.contains("closing")) clearDismissPosition();
        }, 300);
    }
});

function cancelDrag(event) {
    if (drag?.id !== event.pointerId) return;
    suppressClick = true;
    resetDrag();
}

grab.addEventListener("pointercancel", cancelDrag);
grab.addEventListener("lostpointercapture", cancelDrag);
grab.addEventListener("click", (event) => {
    // Pointer releases may also generate a click, even after a drag.
    // Keyboard activation and the explicit dismiss click have detail === 0.
    const fromPointer = event.detail !== 0 || (event.isTrusted && event.pointerType);
    if ((suppressClick || drag) && fromPointer) {
        event.preventDefault();
        event.stopImmediatePropagation();
    }
});
