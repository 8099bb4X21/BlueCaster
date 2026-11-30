//! The channel hopping box typed into: Manual takes a list of Wi-Fi
//! channels (1-14, in any order and form ui_model::view::adapter
//! parse_afh_channels reads) when it is left or Enter is pressed; anything
//! else is not saved; Auto shows what it avoids and takes no typing.

use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AnyWindowHandle, TestAppContext};
use serde_json::json;

use super::*;
use crate::testing::{Harness, snapshot};

fn open(cx: &mut TestAppContext, afh: &str) -> (Harness, AnyWindowHandle, Entity<Adapter>) {
    let mut s = snapshot();
    s["settings"]["afh"] = json!(afh);
    let mut h = Harness::start(cx, s);
    let (w, a) = h.open_sized(cx, (1000., 1400.), |window, cx| cx.new(|cx| Adapter::new(window, cx)));
    (h, w, a)
}

/// The box takes the keys one at a time, as the user types (it shows the
/// adapter's state again whenever it draws)
fn type_channels(h: &mut Harness, cx: &mut TestAppContext, w: AnyWindowHandle, a: &Entity<Adapter>, text: &str) {
    let input = cx.read(|cx| a.read(cx).afh_input.clone());
    h.on(cx, w, |window, cx| input.update(cx, |s, cx| s.focus(window, cx)));
    // Select all and delete, then what the box shows is told before it draws
    cx.update_window(w, |_, window, cx| {
        window.press("ctrl-a", cx);
        window.dispatch_keystroke(gpui_kit::Keystroke::parse("backspace").unwrap(), cx);
    })
    .unwrap();
    h.settle(cx);
    h.type_text(cx, w, text);
}

fn saved_afh(h: &Harness) -> Vec<String> {
    h.calls("settings.set").iter().map(|p| p["settings"]["afh"].as_str().unwrap_or_default().to_owned()).collect()
}

#[gpui_kit::test]
fn manual_channels_are_saved_when_entered(cx: &mut TestAppContext) {
    let (mut h, w, a) = open(cx, "1,6");
    type_channels(&mut h, cx, w, &a, " 11 , 1 6 ");
    assert_eq!(cx.read(|cx| a.read(cx).afh_channels.clone()), " 11 , 1 6 ");
    assert!(saved_afh(&h).is_empty(), "saved while typing");
    h.key(cx, w, "enter");
    assert_eq!(saved_afh(&h), ["1,6,11"]);
    // Out of range or no number: kept in the box, not saved
    for bad in ["15", "0", "6;11", "abc"] {
        type_channels(&mut h, cx, w, &a, bad);
        h.key(cx, w, "enter");
        assert_eq!(saved_afh(&h).len(), 1, "{bad:?} saved");
        assert!(cx.read(|cx| afh_channels_bad(true, &a.read(cx).afh_channels)));
    }
    // An empty box saves nothing either
    type_channels(&mut h, cx, w, &a, "");
    h.key(cx, w, "enter");
    assert_eq!(saved_afh(&h).len(), 1);
    // Left with Tab
    type_channels(&mut h, cx, w, &a, "0x3,13");
    h.key(cx, w, "tab");
    assert_eq!(saved_afh(&h).last().map(String::as_str), Some("3,13"));
}

/// The box being typed into is never put back to what it showed before,
/// whatever is drawn between two keys: Ctrl+A and Backspace as two separate
/// presses, each followed by a frame, empty it, and a new state from the core
/// while it has the keyboard leaves what is typed. The old UI's input kept
/// its own text until left.
#[gpui_kit::test]
fn the_box_being_typed_into_is_never_put_back(cx: &mut TestAppContext) {
    let (mut h, w, a) = open(cx, "1,6");
    let input = cx.read(|cx| a.read(cx).afh_input.clone());
    let shown = |cx: &TestAppContext| cx.read(|cx| input.read(cx).value().to_string());
    h.on(cx, w, |window, cx| input.update(cx, |s, cx| s.focus(window, cx)));
    h.on(cx, w, |window, cx| window.press("ctrl-a", cx));
    h.on(cx, w, |window, cx| window.press("backspace", cx));
    assert_eq!(shown(cx), "");
    h.on(cx, w, |window, cx| window.input("11", cx));
    assert_eq!(shown(cx), "11");
    // The core's state changes meanwhile (another setting): the box keeps it
    h.edit(cx, |s| s["settings"]["media_keys"] = json!(true));
    assert_eq!(shown(cx), "11");
    assert!(saved_afh(&h).is_empty(), "saved while typing");
    // Left: saved, and shown as typed
    h.key(cx, w, "tab");
    assert_eq!(saved_afh(&h), ["11"]);
    assert_eq!(shown(cx), "11");
}

#[gpui_kit::test]
fn auto_takes_no_typing(cx: &mut TestAppContext) {
    let (mut h, w, a) = open(cx, "auto");
    type_channels(&mut h, cx, w, &a, "6");
    h.key(cx, w, "enter");
    assert!(saved_afh(&h).is_empty());
    assert_eq!(cx.read(|cx| a.read(cx).afh_input.read(cx).value().to_string()), "");
}

/// Hearing aids have a switch of their own in developer mode, also on an
/// adapter without LE Audio, where the LE Audio switch is not shown
/// (discussion #584)
#[gpui_kit::test]
fn the_hearing_aid_switch_saves_its_own_setting(cx: &mut TestAppContext) {
    let mut s = snapshot();
    s["settings"]["developer_mode"] = json!(true);
    s["adapter"]["le_audio"] = json!(false);
    let mut h = Harness::start(cx, s);
    let (w, _) = h.open_sized(cx, (1000., 1400.), |window, cx| cx.new(|cx| Adapter::new(window, cx)));
    h.on(cx, w, |window, cx| window.click("hearing-aids", cx));
    h.settle(cx);
    let saved = h.calls("settings.set");
    let last = &saved.last().expect("saved")["settings"];
    assert_eq!((&last["hearing_aids"], &last["le_audio_experimental"]), (&json!(true), &json!(false)));
}

/// Share with Windows (experimental), in developer mode on a WinUSB adapter:
/// a scan lists what it found, Add puts a peripheral on the list (not one
/// whose address changes), a typed address is added with Enter, the switch
/// turns sharing on with the adapter, and a peripheral is removed again.
/// Without developer mode the section is gone.
#[gpui_kit::test]
fn peripherals_to_share_are_found_typed_and_removed(cx: &mut TestAppContext) {
    use crate::testing::Answer;
    let mut s = snapshot();
    s["settings"]["developer_mode"] = json!(true);
    s["adapter"]["adapters"] = json!([{
        "instance_id": "USB\\VID_0BDA&PID_A729\\1", "vid": 0x0bda, "pid": 0xa729, "display_name": "RTL8761BU",
        "device_name": "", "vendor": "Realtek", "driver": "winusb", "driver_service": "WinUSB", "firmware_files": []
    }]);
    let mut h = Harness::start(cx, s);
    let (w, a) = h.open_sized(cx, (1000., 2400.), |window, cx| cx.new(|cx| Adapter::new(window, cx)));
    let saved = |h: &Harness| h.calls("settings.set").last().map(|p| p["settings"].clone()).expect("saved");
    let peers = |h: &Harness| saved(h)["shared_radio_peers"].clone();
    let id = |s: &str| SharedString::from(s.to_owned());

    // The scan: busy until it answers, then its peripherals
    h.answer("shared_radio.scan", Answer::Hold);
    h.on(cx, w, |window, cx| window.click("shared-scan", cx));
    assert_eq!(h.calls("shared_radio.scan"), [json!({"seconds": 8})]);
    assert!(cx.read(|cx| a.read(cx).shared_scanning));
    let found = json!([
        {"address": "AC:8E:BD:28:83:A3", "name": "Xbox Wireless Controller", "rssi": -52, "appearance": 964,
         "random": false, "connectable": true},
        {"address": "5A:01:02:03:04:05", "name": "", "rssi": -80, "appearance": 0, "random": true, "connectable": true},
        {"address": "11:22:33:44:55:66", "name": "", "rssi": -90, "appearance": 0, "random": false, "connectable": false}
    ]);
    h.release(cx, "shared_radio.scan", Ok(found));
    assert!(!cx.read(|cx| a.read(cx).shared_scanning));
    assert_eq!(cx.read(|cx| a.read(cx).shared_found.as_ref().map(Vec::len)), Some(2));
    // A changing address cannot be added
    assert_eq!(h.on(cx, w, |window, _| window.find(id("shared-add-5A:01:02:03:04:05")).disabled()), Some(true));
    h.on(cx, w, |window, cx| window.click(id("shared-add-AC:8E:BD:28:83:A3"), cx));
    assert_eq!(peers(&h), json!([{"address": "AC:8E:BD:28:83:A3", "name": "Xbox Wireless Controller"}]));
    assert_eq!(saved(&h)["shared_radio_adapter"], json!("0BDA:A729"));
    // Listed: Added, and not again
    assert_eq!(h.on(cx, w, |window, _| window.find(id("shared-add-AC:8E:BD:28:83:A3")).disabled()), Some(true));

    // A typed address, with Enter; the box is emptied
    let input = cx.read(|cx| a.read(cx).shared_input.clone());
    h.on(cx, w, |window, cx| input.update(cx, |s, cx| s.focus(window, cx)));
    h.type_text(cx, w, "f3:11:22:33:44:55");
    h.key(cx, w, "enter");
    assert_eq!(peers(&h)[1], json!({"address": "F3:11:22:33:44:55", "name": ""}));
    assert_eq!(cx.read(|cx| input.read(cx).value().to_string()), "");

    // On, with the adapter
    h.on(cx, w, |window, cx| window.click("shared-radio", cx));
    assert_eq!(
        (&saved(&h)["shared_radio_enabled"], &saved(&h)["shared_radio_adapter"]),
        (&json!(true), &json!("0BDA:A729"))
    );

    // Removed
    h.on(cx, w, |window, cx| window.click(id("shared-remove-AC:8E:BD:28:83:A3"), cx));
    assert_eq!(peers(&h), json!([{"address": "F3:11:22:33:44:55", "name": ""}]));

    // Developer mode off: the section is gone, the list kept
    h.edit(cx, |s| s["settings"]["developer_mode"] = json!(false));
    assert!(h.on(cx, w, |window, _| window.try_find("shared-radio").is_none()));
}
