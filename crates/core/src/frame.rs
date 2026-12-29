use uuid::Uuid;

const DESIGN: (f32, f32) = (1280., 860.);
const SHARE: f32 = 0.9;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Area {
    pub fn first(room: Self) -> Self {
        let first = Self {
            width: DESIGN.0.min(room.width * SHARE),
            height: DESIGN.1.min(room.height * SHARE),
            ..room
        };
        first.centered(room)
    }

    pub fn centered(self, room: Self) -> Self {
        Self {
            x: room.x + (room.width - self.width) / 2.,
            y: room.y + (room.height - self.height) / 2.,
            ..self
        }
    }

    pub fn within(self, room: Self) -> Option<Self> {
        let (x, y) = (self.x + self.width / 2., self.y + self.height / 2.);
        let seen = (room.x..=room.x + room.width).contains(&x)
            && (room.y..=room.y + room.height).contains(&y);
        let fits = self.width <= room.width && self.height <= room.height;
        (seen && fits).then(|| Self {
            x: self.x.clamp(room.x, room.x + room.width - self.width),
            y: self.y.clamp(room.y, room.y + room.height - self.height),
            ..self
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub area: Area,
    pub maximized: bool,
    pub screen: Option<Uuid>,
}
