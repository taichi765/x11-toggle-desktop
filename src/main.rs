use xcb::x;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (conn, screen_num) = xcb::Connection::connect(None)?;

    let setup = conn.get_setup();
    let window = setup.roots().nth(screen_num as usize).unwrap().root();

    // Get Atom for _NET_SHOWING_DESKTOP
    let cookie = conn.send_request(&x::InternAtom {
        only_if_exists: true,
        name: b"_NET_SHOWING_DESKTOP",
    });
    let wm_showing_desktop = conn.wait_for_reply(cookie)?.atom();

    // Get value of _NET_SHOWING_DESKTOP
    let cookie = conn.send_request(&x::GetProperty {
        delete: false,
        window,
        property: wm_showing_desktop,
        r#type: x::ATOM_CARDINAL,
        long_offset: 0,
        long_length: 1024,
    });
    let reply = conn
        .wait_for_reply(cookie)
        .expect("failed to get _NET_SHOWING_DESKTOP");
    let state_to_set = match reply.value::<u32>()[0] {
        0 => 1,
        1 => 0,
        n => panic!("unknown _NET_SHOWING_DESKTOP value: {}", n),
    };

    // Set new value to _NET_SHOWING_DESKTOP
    let data = x::ClientMessageData::Data32([state_to_set, 0, 0, 0, 0]);
    let event = x::ClientMessageEvent::new(window, wm_showing_desktop, data);

    let cookie = conn.send_request_checked(&x::SendEvent {
        propagate: false,
        destination: x::SendEventDest::Window(window),
        event_mask: x::EventMask::SUBSTRUCTURE_REDIRECT | x::EventMask::STRUCTURE_NOTIFY,
        event: &event,
    });
    conn.check_request(cookie)?;

    Ok(())
}
