//! Door management and animations.
//! Translated from engdoor.h / engdoor.cpp

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorState {
    Open = 1,
    Opening = 2,
    Closed = 3,
    Closing = 4,
}

pub struct GDoor {
    pub name: String,
    pub state: DoorState,
    pub open_percent: i32,
    pub locked: bool,
    pub auto_close_time: i32,
    pub stay_open_timer: i32,
}

impl GDoor {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            state: DoorState::Closed,
            open_percent: 0,
            locked: false,
            auto_close_time: 100,
            stay_open_timer: 0,
        }
    }

    pub fn set_lock(&mut self, locked: bool) {
        self.locked = locked;
    }

    pub fn get_lock(&self) -> bool {
        self.locked
    }

    pub fn open(&mut self) -> i32 {
        if self.locked {
            return -1;
        }
        if self.state == DoorState::Closed || self.state == DoorState::Closing {
            self.state = DoorState::Opening;
            self.stay_open_timer = self.auto_close_time;
        }
        0
    }

    pub fn close(&mut self) -> i32 {
        if self.locked {
            return -1;
        }
        if self.state == DoorState::Open || self.state == DoorState::Opening {
            self.state = DoorState::Closing;
        }
        0
    }

    pub fn open_ex(&mut self, toggle: i32) -> i32 {
        if toggle != 0 {
            if self.state == DoorState::Closed || self.state == DoorState::Closing {
                self.open()
            } else {
                self.close()
            }
        } else {
            self.open()
        }
    }

    pub fn animate(&mut self) -> i32 {
        match self.state {
            DoorState::Opening => {
                self.open_percent += 5;
                if self.open_percent >= 100 {
                    self.open_percent = 100;
                    self.state = DoorState::Open;
                }
            }
            DoorState::Open => {
                if self.auto_close_time > 0 {
                    self.stay_open_timer -= 1;
                    if self.stay_open_timer <= 0 {
                        self.close();
                    }
                }
            }
            DoorState::Closing => {
                self.open_percent -= 5;
                if self.open_percent <= 0 {
                    self.open_percent = 0;
                    self.state = DoorState::Closed;
                }
            }
            DoorState::Closed => {}
        }
        0
    }
}
