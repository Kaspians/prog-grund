use std::ops::{Add, AddAssign, Mul, Neg, Sub};

#[derive(Debug, Clone, Copy)]
/// Simple f32 2D vector
pub struct Vec2(pub f32, pub f32);

impl Vec2 {
    /// $ vector(a,b) $
    /// # Example
    /// ```rust
    /// use edaa8x_labs::shared::vector::Vec2;
    /// let (a, b) = (3.0, 4.0);
    /// let v = Vec2(a, b);
    /// assert_eq!((v.0, v.1), (a, b));
    /// ```
    pub fn new(x: f32, y: f32) -> Self {
        Self(x, y)
    }
    /// $ |vector(a,b)|  = (a²+b²)^½ $
    /// # Example
    /// ```rust
    /// use edaa8x_labs::shared::vector::Vec2;
    /// let (a, b) = (3.0, 4.0);
    /// let v = Vec2(a, b);
    /// assert_eq!(v.abs(), (a.powi(2)+b.powi(2)).sqrt() );
    /// ```
    pub fn abs(self) -> f32 {
        self.0.hypot(self.1) // == ((self.0).powi(2) + (self.1).powi(2)).sqrt()
    }
    /// Rotate self **counter-clockwise** by a number of degrees
    /// Imagine self as the x-axis and perpendicular vector as the y-axis, and it become easy.
    /// $$
    /// x, y = vector(a,b), vector(-b,a)
    /// c, s = cos(rad), sin(rad)
    /// v = x*c + y*s = vector(ac-bs, bc+as)
    /// $$
    /// # Example
    /// ```rust
    /// use edaa8x_labs::shared::vector::Vec2;
    /// let (a, b) = (3.0, 4.0);
    /// let mut v = Vec2(a, b);     v.rotate(90.0);
    /// assert_eq!((v.0.round(), v.1.round()), (-b, a));
    /// ```
    pub fn rotate(&mut self, angle: f32) {
        let perp = Vec2(-self.1, self.0);
        let rad = angle.to_radians();
        let (c, s) = (rad.cos(), rad.sin());
        let rotated = self.clone() * c + perp * s;
        (self.0, self.1) = (rotated.0, rotated.1);
    }
}
impl Add for Vec2 {
    type Output = Self;
    /// $ vector(a,b) + vector(c,d) = vector(a+c,b+d) $
    /// # Example
    /// ```rust
    /// use edaa8x_labs::shared::vector::Vec2;
    /// let (a, b, c, d) = (3.0, 4.0, 5.0, 12.0);
    /// let v = Vec2(a, b) + Vec2(c, d);
    /// assert_eq!((v.0, v.1), (a+c, b+d));
    /// ```
    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}
/// $ vector(a,b) += vector(c,d) $
/// # Example
/// ```rust
/// use edaa8x_labs::shared::vector::Vec2;
/// let (a, b, c, d) = (3.0, 4.0, 5.0, 12.0);
/// let mut v = Vec2(a, b);  v += Vec2(c, d);
/// assert_eq!((v.0, v.1), (a+c, b+d));
/// ```
impl AddAssign for Vec2 {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
        self.1 += rhs.1;
    }
}
impl Sub for Vec2 {
    /// $ vector(a,b) - vector(c,d) = vector(a-c,b-d) $
    type Output = Self;
    /// # Example
    /// ```rust
    /// use edaa8x_labs::shared::vector::Vec2;
    /// let (a, b, c, d) = (3.0, 4.0, 5.0, 12.0);
    /// let v = Vec2(a, b) - Vec2(c, d);
    /// assert_eq!((v.0, v.1), (a-c, b-d));
    /// ```
    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0, self.1 - rhs.1)
    }
}
impl Mul for Vec2 {
    type Output = Self;
    /// **Vector multiplication**
    /// $ vector(a,b) * vector(c,d) = vector(ac,bd) $
    /// # Example
    /// ```rust
    /// use edaa8x_labs::shared::vector::Vec2;
    /// let (a, b, c, d) = (3.0, 4.0, 5.0, 12.0);
    /// let v = Vec2(a, b) * Vec2(c, d);
    /// assert_eq!((v.0, v.1), (a*c, b*d));
    /// ```
    fn mul(self, rhs: Self) -> Self::Output {
        Self(self.0 * rhs.0, self.1 * rhs.1)
    }
}
impl Mul<f32> for Vec2 {
    type Output = Self;
    /// **Skalar multiplication**
    /// $ vector(a,b) * c = vector(ac,bc) $
    /// # Example
    /// ```rust
    /// use edaa8x_labs::shared::vector::Vec2;
    /// let (a, b, c) = (1.0, 2.0, 3.0);
    /// let v = Vec2(a, b) * c;
    /// assert_eq!((v.0, v.1), (a*c, b*c));
    /// ```
    fn mul(self, rhs: f32) -> Self::Output {
        Self(self.0 * rhs, self.1 * rhs)
    }
}
impl Neg for Vec2 {
    type Output = Self;
    /// $ -vector(a,b)  = vector(-a,-b) $
    /// # Example
    /// ```rust
    /// use edaa8x_labs::shared::vector::Vec2;
    /// let (a, b) = (3.0, 4.0);
    /// let v = - Vec2(a, b);
    /// assert_eq!((v.0, v.1), (-a, -b));
    /// ```
    fn neg(self) -> Self::Output {
        Self(-self.0, -self.1)
    }
}
