use jni::{
    objects::{JObject, JValue},
    sys::jobject,
    JNIEnv, JavaVM,
};

pub(super) fn export_file(name: String, content: String) -> jni::errors::Result<()> {
    let context = ndk_context::android_context();
    // The Android context and VM are supplied by the application's activity.
    let vm = unsafe { JavaVM::from_raw(context.vm().cast()) }?;
    let activity = unsafe { JObject::from_raw(context.context() as jobject) };
    let mut env = vm.attach_current_thread()?;
    let result = env.with_local_frame(32, |env| {
        let resolver = env
            .call_method(
                &activity,
                "getContentResolver",
                "()Landroid/content/ContentResolver;",
                &[],
            )?
            .l()?;
        let collection = env
            .get_static_field(
                "android/provider/MediaStore$Downloads",
                "EXTERNAL_CONTENT_URI",
                "Landroid/net/Uri;",
            )?
            .l()?;
        let values = env.new_object("android/content/ContentValues", "()V", &[])?;
        for (key, value) in [
            ("_display_name", name.as_str()),
            ("mime_type", "application/json"),
            ("relative_path", "Download/"),
        ] {
            let key = env.new_string(key)?;
            let value = env.new_string(value)?;
            env.call_method(
                &values,
                "put",
                "(Ljava/lang/String;Ljava/lang/String;)V",
                &[JValue::Object(&key), JValue::Object(&value)],
            )?;
        }
        set_pending(env, &values, 1)?;
        let uri = env
            .call_method(
                &resolver,
                "insert",
                "(Landroid/net/Uri;Landroid/content/ContentValues;)Landroid/net/Uri;",
                &[JValue::Object(&collection), JValue::Object(&values)],
            )?
            .l()?;
        if uri.is_null() {
            return Err(jni::errors::Error::NullPtr("MediaStore insert"));
        }
        let result = write_file(env, &resolver, &uri, &values, content.as_bytes());
        if result.is_err() {
            if env.exception_check().unwrap_or(false) {
                let _ = env.exception_clear();
            }
            let _ = env.call_method(
                &resolver,
                "delete",
                "(Landroid/net/Uri;Ljava/lang/String;[Ljava/lang/String;)I",
                &[
                    JValue::Object(&uri),
                    JValue::Object(&JObject::null()),
                    JValue::Object(&JObject::null()),
                ],
            );
        }
        result
    });
    if result.is_err() && env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
    result
}

fn set_pending(env: &mut JNIEnv, values: &JObject, pending: i32) -> jni::errors::Result<()> {
    let key = env.new_string("is_pending")?;
    let value = env.new_object("java/lang/Integer", "(I)V", &[JValue::Int(pending)])?;
    env.call_method(
        values,
        "put",
        "(Ljava/lang/String;Ljava/lang/Integer;)V",
        &[JValue::Object(&key), JValue::Object(&value)],
    )?;
    Ok(())
}

fn write_file(
    env: &mut JNIEnv,
    resolver: &JObject,
    uri: &JObject,
    values: &JObject,
    content: &[u8],
) -> jni::errors::Result<()> {
    let stream = env
        .call_method(
            resolver,
            "openOutputStream",
            "(Landroid/net/Uri;)Ljava/io/OutputStream;",
            &[JValue::Object(uri)],
        )?
        .l()?;
    let write = env
        .byte_array_from_slice(content)
        .and_then(|bytes| env.call_method(&stream, "write", "([B)V", &[JValue::Object(&bytes)]));
    if write.is_err() && env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
    let close = env.call_method(&stream, "close", "()V", &[]);
    write?;
    close?;
    env.call_method(values, "clear", "()V", &[])?;
    set_pending(env, values, 0)?;
    let updated = env.call_method(
        resolver,
        "update",
        "(Landroid/net/Uri;Landroid/content/ContentValues;Ljava/lang/String;[Ljava/lang/String;)I",
        &[
            JValue::Object(uri),
            JValue::Object(values),
            JValue::Object(&JObject::null()),
            JValue::Object(&JObject::null()),
        ],
    )?.i()?;
    if updated != 1 {
        return Err(jni::errors::Error::NullPtr("MediaStore update"));
    }
    Ok(())
}
