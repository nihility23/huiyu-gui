
/**
 * 布局约束
 */
pub enum Constraints{

}

/***
 * Render Object
 */
pub trait  RenderObject{

    /**
     * 测量
     */
    fn measure(&self, constraints: &Constraints) -> f32;

    /*
     ** 布局
     */
    fn layout(&self, constraints: &Constraints) -> f32;

    /**
     *  绘制
     */
    fn paint(&self);

    /**
     * 触摸检查
     */
    fn hit_check(&self);
}