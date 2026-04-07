use sh_lib::{IReport, SmartDevice, SmartHouse, SmartRoom};

fn main() {
    let socket1 = SmartDevice::new_socket();
    let socket2 = SmartDevice::new_socket();
    let termometer1 = SmartDevice::new_termometer();
    let termometer2 = SmartDevice::new_termometer();

    let room1 = SmartRoom::new(vec![socket1, termometer1]);
    let room2 = SmartRoom::new(vec![socket2, termometer2]);

    let mut house1 = SmartHouse::new(vec![room1, room2]);
    println!("House Report:\n{}", house1.report());

    let found_socket = house1.get_room_mut(0).get_device_mut(0);
    if let SmartDevice::Socket(socket) = found_socket {
        socket.turn_on();
    }

    println!("House Report After Turning On Socket:\n{}", house1.report());
}
