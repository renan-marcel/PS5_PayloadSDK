#![cfg_attr(panic = "abort", no_std)]
use ps5_samples::{entry, Args};
entry!(run);

use core::ffi::c_char;
extern "C" {
    fn sceNotificationSend(user: i32, logged: bool, payload: *const c_char) -> i32;
}
fn run(_: Args) -> i32 {
    let data=cr#"{"rawData":{"viewTemplateType":"InteractiveToastTemplateB","channelType":"Downloads","useCaseId":"IDC","toastOverwriteType":"No","isImmediate":true,"priority":100,"viewData":{"icon":{"type":"Predefined","parameters":{"icon":"download"}},"message":{"body":"Hello World!"},"subMessage":{"body":"notify sample"},"actions":[]}},"localNotificationId":"588193127"}"#;
    unsafe { sceNotificationSend(0xfe, true, data.as_ptr()) }
}
