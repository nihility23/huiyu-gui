use huiyu_gui_core::component::widget::input::Input;

fn main() {
    println!("=== Huiyu GUI Input Example ===\n");

    // 创建 Input 组件
    let mut input = Input::new();
    input.placeholder = "请输入内容...".to_string();

    println!("1. 创建 Input，未设置字体");
    println!("   文本内容: {:?}", input.text);
    println!("   占位符: {:?}", input.placeholder);

    // 测试文本编辑功能
    println!("\n2. 测试文本编辑功能:");
    input.set_text("Hello, 世界!");
    println!("   设置文本: {:?}", input.text);

    input.insert_char('你');
    input.insert_char('好');
    println!("   插入字符: {:?}", input.text);

    input.move_cursor_left();
    input.backspace();
    println!("   删除字符: {:?}", input.text);

    println!("\n=== 示例完成 ===");
}
