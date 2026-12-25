// --------------------------- 8. Recorte de regiões (clipping) ---------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn novo(x: i32, y: i32, w: i32, h: i32) -> Self { Self { x, y, w, h } }

    pub fn contem(&self, px: i32, py: i32) -> bool {
        px >= self.x && py >= self.y && px < self.x + self.w && py < self.y + self.h
    }

    pub fn intersecao(&self, o: Rect) -> Option<Rect> {
        let x0 = if self.x > o.x { self.x } else { o.x };
        let y0 = if self.y > o.y { self.y } else { o.y };
        let x1 = {
            let a = self.x + self.w;
            let b = o.x + o.w;
            if a < b { a } else { b }
        };
        let y1 = {
            let a = self.y + self.h;
            let b = o.y + o.h;
            if a < b { a } else { b }
        };
        if x1 > x0 && y1 > y0 { Some(Rect::novo(x0, y0, x1 - x0, y1 - y0)) } else { None }
    }
}
