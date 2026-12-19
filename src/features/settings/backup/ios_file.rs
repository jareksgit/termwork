use std::cell::RefCell;

use futures_channel::oneshot;
use objc2::{
    define_class, rc::Retained, runtime::ProtocolObject, DefinedClass, MainThreadMarker,
    MainThreadOnly,
};
use objc2_foundation::{NSArray, NSObject, NSObjectProtocol, NSString, NSURL};
use objc2_ui_kit::{UIDocumentPickerDelegate, UIDocumentPickerViewController, UIViewController};

use super::data::BackupError;

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = RefCell<Option<oneshot::Sender<Option<String>>>>]
    struct BackupPickerDelegate;

    unsafe impl NSObjectProtocol for BackupPickerDelegate {}

    unsafe impl UIDocumentPickerDelegate for BackupPickerDelegate {
        #[unsafe(method(documentPicker:didPickDocumentsAtURLs:))]
        fn picked(&self, _picker: &UIDocumentPickerViewController, urls: &NSArray<NSURL>) {
            let path = urls.firstObject().and_then(|url| url.path()).map(|path| path.to_string());
            if let Some(sender) = self.ivars().borrow_mut().take() {
                let _ = sender.send(path);
            }
        }

        #[unsafe(method(documentPickerWasCancelled:))]
        fn cancelled(&self, _picker: &UIDocumentPickerViewController) {
            if let Some(sender) = self.ivars().borrow_mut().take() {
                let _ = sender.send(None);
            }
        }
    }
);

async fn present_picker(
    picker: Retained<UIDocumentPickerViewController>,
    mtm: MainThreadMarker,
) -> Result<Option<String>, BackupError> {
    use dioxus::mobile::tao::platform::ios::WindowExtIOS;
    let window = dioxus::mobile::window();
    let controller = window
        .window
        .ui_view_controller()
        .cast::<UIViewController>();
    // Tao exposes the controller owned by the current Dioxus window.
    let controller = unsafe { controller.as_ref() }.ok_or(BackupError::File)?;
    let (sender, receiver) = oneshot::channel();
    let delegate = BackupPickerDelegate::alloc(mtm).set_ivars(RefCell::new(Some(sender)));
    let delegate: Retained<BackupPickerDelegate> =
        unsafe { objc2::msg_send![super(delegate), init] };
    picker.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    controller.presentViewController_animated_completion(&picker, true, None);
    let result = receiver.await.map_err(|_| BackupError::File);
    drop(delegate);
    result
}

pub(super) async fn import_file() -> Result<Option<String>, BackupError> {
    let mtm = MainThreadMarker::new().ok_or(BackupError::File)?;
    // Import mode copies the selected document into the app's sandbox.
    #[allow(deprecated)]
    let picker = UIDocumentPickerViewController::initWithDocumentTypes_inMode(
        UIDocumentPickerViewController::alloc(mtm),
        &NSArray::from_retained_slice(&[NSString::from_str("public.json")]),
        objc2_ui_kit::UIDocumentPickerMode::Import,
    );
    let Some(path) = present_picker(picker, mtm).await? else {
        return Ok(None);
    };
    let content = std::fs::read_to_string(path).map_err(|_| BackupError::File)?;
    Ok(Some(content))
}

pub(super) async fn export_file(name: String, content: String) -> Result<bool, BackupError> {
    let mtm = MainThreadMarker::new().ok_or(BackupError::File)?;
    let temp = tempfile::tempdir().map_err(|_| BackupError::File)?;
    let path = temp.path().join(name);
    std::fs::write(&path, content).map_err(|_| BackupError::File)?;
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    let picker = UIDocumentPickerViewController::initForExportingURLs_asCopy(
        UIDocumentPickerViewController::alloc(mtm),
        &NSArray::from_retained_slice(&[url]),
        true,
    );
    Ok(present_picker(picker, mtm).await?.is_some())
}
