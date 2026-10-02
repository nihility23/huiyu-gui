
/// 变换枚举，支持平移、缩放、旋转变换或无变换
#[derive(Default,Clone,Debug)]
pub enum Transform{
    /// 无变换（默认）
    #[default]
    None,
    /// 平移变换
    Translate(Translate),
    /// 缩放变换
    Scale(Scale),
    /// 旋转变换
    Rotate(Rotation),
}



/// 平移变换，沿 X/Y 轴移动指定距离
#[derive(Debug, Clone)]
pub struct Translate{
    /// X 轴偏移量
    pub x: f32,
    /// Y 轴偏移量
    pub y: f32,
}

/// 缩放变换，按 X/Y 轴分别缩放
#[derive(Debug, Clone)]
pub struct Scale{
    /// X 轴缩放比例
    pub x: f32,
    /// Y 轴缩放比例
    pub y: f32,
}

/// 旋转变换，绕原点旋转指定角度
#[derive(Debug, Clone)]
pub struct Rotation{
    /// 旋转角度（弧度）
    pub angle: f32,
}

/// 2D 仿射变换矩阵（齐次坐标线性部分）：
/// `[a c e; b d f; 0 0 1]`，点映射为
/// `x' = a*x + c*y + e`，`y' = b*x + d*y + f`。
///
/// 与 tiny-skia `Transform::from_row(sx, ky, kx, sy, tx, ty)` 的入参顺序一一对应
/// （sx=a, ky=b, kx=c, sy=d, tx=e, ty=f），渲染后端可直接转换。
///
/// 链式语义采用 HTML5 Canvas / Android Canvas 惯例：`translate` / `scale` / `rotate`
/// 等方法表示在当前矩阵**右侧**复合新操作（局部空间语义），即 `M ← M · Op`。
#[derive(Clone, Copy, Debug)]
pub struct Affine {
    pub a: f32, pub b: f32,
    pub c: f32, pub d: f32,
    pub e: f32, pub f: f32,
}

impl Affine {
    /// 单位矩阵（无变换）
    pub fn identity() -> Self {
        Self { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 }
    }

    /// 是否为单位矩阵（容差比较，用于跳过无谓的矩阵复合）
    pub fn is_identity(&self) -> bool {
        (self.a - 1.0).abs() < 1e-6
            && self.b.abs() < 1e-6
            && self.c.abs() < 1e-6
            && (self.d - 1.0).abs() < 1e-6
            && self.e.abs() < 1e-6
            && self.f.abs() < 1e-6
    }

    /// 纯平移矩阵
    pub fn translation(tx: f32, ty: f32) -> Self {
        Self { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: tx, f: ty }
    }

    /// 纯缩放矩阵
    pub fn scaling(sx: f32, sy: f32) -> Self {
        Self { a: sx, b: 0.0, c: 0.0, d: sy, e: 0.0, f: 0.0 }
    }

    /// 绕原点旋转矩阵（弧度，顺时针为正，与屏幕坐标系 y 轴向下一致）
    pub fn rotation(rad: f32) -> Self {
        let (sin, cos) = rad.sin_cos();
        Self { a: cos, b: sin, c: -sin, d: cos, e: 0.0, f: 0.0 }
    }

    /// 当前矩阵右乘平移（M ← M · T），即 HTML5 `canvas.translate` 语义
    pub fn then_translate(self, tx: f32, ty: f32) -> Self {
        Self { e: self.a * tx + self.c * ty + self.e,
               f: self.b * tx + self.d * ty + self.f,
               ..self }
    }

    /// 当前矩阵右乘缩放（M ← M · S），即 HTML5 `canvas.scale` 语义
    pub fn then_scale(self, sx: f32, sy: f32) -> Self {
        Self { a: self.a * sx, b: self.b * sx, c: self.c * sy, d: self.d * sy, ..self }
    }

    /// 当前矩阵右乘旋转（M ← M · R，绕局部原点），即 HTML5 `canvas.rotate` 语义
    pub fn then_rotate(self, rad: f32) -> Self {
        let (sin, cos) = rad.sin_cos();
        Self {
            a: self.a * cos + self.c * sin,
            b: self.b * cos + self.d * sin,
            c: self.c * cos - self.a * sin,
            d: self.d * cos - self.b * sin,
            ..self
        }
    }

    /// 当前矩阵右乘“绕指定点 (cx, cy) 旋转”，即 T(cx,cy)·R·T(-cx,-cy) 复合
    pub fn then_rotate_at(self, rad: f32, cx: f32, cy: f32) -> Self {
        self.then_translate(cx, cy).then_rotate(rad).then_translate(-cx, -cy)
    }

    /// 两个仿射矩阵相乘（self · other）：other 先作用于局部坐标，再由 self 变换
    pub fn multiplied(&self, other: &Affine) -> Self {
        Self {
            a: self.a * other.a + self.c * other.b,
            b: self.b * other.a + self.d * other.b,
            c: self.a * other.c + self.c * other.d,
            d: self.b * other.c + self.d * other.d,
            e: self.a * other.e + self.c * other.f + self.e,
            f: self.b * other.e + self.d * other.f + self.f,
        }
    }

    /// 映射一个点
    pub fn map_point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.a * x + self.c * y + self.e, self.b * x + self.d * y + self.f)
    }

    /// 将轴对齐矩形变换后返回其**轴对齐外接包围盒** (min_x, min_y, max_x, max_y)：
    /// 四角映射后取极值，用于旋转/错切下脏区的保守估计。
    pub fn map_rect(&self, x: f32, y: f32, w: f32, h: f32) -> (f32, f32, f32, f32) {
        let (x1, y1) = self.map_point(x, y);
        let (x2, y2) = self.map_point(x + w, y);
        let (x3, y3) = self.map_point(x + w, y + h);
        let (x4, y4) = self.map_point(x, y + h);
        (
            x1.min(x2).min(x3).min(x4),
            y1.min(y2).min(y3).min(y4),
            x1.max(x2).max(x3).max(x4),
            y1.max(y2).max(y3).max(y4),
        )
    }

    /// 大致的均匀缩放系数（脏区描边宽度膨胀等近似计算用）：
    /// 取两个轴缩放幅度的较大者，旋转不改变模长故不影响结果。
    pub fn max_scale(&self) -> f32 {
        (self.a * self.a + self.b * self.b)
            .sqrt()
            .max((self.c * self.c + self.d * self.d).sqrt())
    }
}