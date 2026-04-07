pub trait IReport {
    fn report(&self) -> String;
}

pub struct SmartTermometer {}

impl SmartTermometer {
    pub fn new() -> Self {
        SmartTermometer {}
    }

    pub fn current_temperature(&self) -> f32 {
        // In a real implementation, this would read from the hardware sensor.
        22.5
    }
}

impl Default for SmartTermometer {
    fn default() -> Self {
        Self::new()
    }
}

impl IReport for SmartTermometer {
    fn report(&self) -> String {
        format!("Current temperature: {} °C", self.current_temperature())
    }
}

pub enum SocketState {
    On,
    Off,
}

pub struct SmartSocket {
    state: SocketState,
    power_consumption: f32, // in watts
}

impl SmartSocket {
    pub fn new() -> Self {
        SmartSocket {
            state: SocketState::Off,
            power_consumption: 100.0,
        }
    }

    pub fn turn_on(&mut self) {
        self.state = SocketState::On;
    }

    pub fn turn_off(&mut self) {
        self.state = SocketState::Off;
    }

    pub fn current_power_consumption(&self) -> f32 {
        match self.state {
            SocketState::On => self.power_consumption,
            _ => 0.0,
        }
    }
}

impl Default for SmartSocket {
    fn default() -> Self {
        Self::new()
    }
}

impl IReport for SmartSocket {
    fn report(&self) -> String {
        let state_str = match self.state {
            SocketState::On => "On",
            SocketState::Off => "Off",
        };
        format!(
            "Socket is {}, Power consumption: {} W",
            state_str,
            self.current_power_consumption()
        )
    }
}

pub enum SmartDevice {
    Termometer(SmartTermometer),
    Socket(SmartSocket),
}

impl SmartDevice {
    pub fn new_termometer() -> Self {
        SmartDevice::Termometer(SmartTermometer::new())
    }

    pub fn new_socket() -> Self {
        SmartDevice::Socket(SmartSocket::new())
    }
}

impl IReport for SmartDevice {
    fn report(&self) -> String {
        match self {
            SmartDevice::Termometer(termometer) => termometer.report(),
            SmartDevice::Socket(socket) => socket.report(),
        }
    }
}

pub struct SmartRoom {
    devices: Vec<SmartDevice>,
}

impl SmartRoom {
    pub fn new(devices: Vec<SmartDevice>) -> Self {
        SmartRoom { devices }
    }

    pub fn get_device(&self, idx: usize) -> &SmartDevice {
        match self.devices.get(idx) {
            Some(device) => device,
            None => panic!("Device index out of bounds"),
        }
    }

    pub fn get_device_mut(&mut self, idx: usize) -> &mut SmartDevice {
        match self.devices.get_mut(idx) {
            Some(device) => device,
            None => panic!("Device index out of bounds"),
        }
    }
}

impl IReport for SmartRoom {
    fn report(&self) -> String {
        let mut report = String::new();
        for (idx, device) in self.devices.iter().enumerate() {
            report.push_str(&format!("Device {}: {}\n", idx, device.report()));
        }
        report
    }
}

pub struct SmartHouse {
    rooms: Vec<SmartRoom>,
}

impl SmartHouse {
    pub fn new(rooms: Vec<SmartRoom>) -> Self {
        SmartHouse { rooms }
    }

    pub fn get_room(&self, idx: usize) -> &SmartRoom {
        match self.rooms.get(idx) {
            Some(room) => room,
            None => panic!("Room index out of bounds"),
        }
    }

    pub fn get_room_mut(&mut self, idx: usize) -> &mut SmartRoom {
        match self.rooms.get_mut(idx) {
            Some(room) => room,
            None => panic!("Room index out of bounds"),
        }
    }
}

impl IReport for SmartHouse {
    fn report(&self) -> String {
        let mut report = String::new();
        for (idx, room) in self.rooms.iter().enumerate() {
            report.push_str(&format!("Room {}:\n{}\n", idx, room.report()));
        }
        report
    }
}

#[cfg(test)]
mod tests;
