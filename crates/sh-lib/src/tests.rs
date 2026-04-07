use rstest::rstest;

use crate::{IReport, SmartDevice, SmartHouse, SmartRoom, SmartSocket, SmartTermometer};

#[rstest]
fn thermometer_report_contains_temperature() {
    let t = SmartTermometer::new();
    let r = t.report();
    assert!(r.contains("Current temperature"));
}

#[rstest]
#[case(false, 0.0)]
#[case(true, 100.0)]
fn socket_power_cases(#[case] turn_on: bool, #[case] expected: f32) {
    let mut s = SmartSocket::new();
    if turn_on {
        s.turn_on();
    }
    assert_eq!(s.current_power_consumption(), expected);
    let rep = s.report();
    assert!(rep.contains(&format!("{}", expected)) || rep.contains("Power consumption"));
}

#[rstest]
fn room_and_house_reports() {
    let mut s1 = SmartDevice::new_socket();
    let t1 = SmartDevice::new_termometer();

    // turn on the socket inside the device
    if let SmartDevice::Socket(ref mut sock) = s1 {
        sock.turn_on();
    }

    let room = SmartRoom::new(vec![s1, t1]);
    let house = SmartHouse::new(vec![room]);
    let r = house.report();
    assert!(r.contains("Device") || r.contains("Room"));
    assert!(r.contains("Current temperature") || r.contains("Power consumption"));
}
