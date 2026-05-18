use huiyu_gui_core::component::widget::text_input::TextInput;

fn main() {
    println!("=== Huiyu GUI TextInput Example ===\n");

    // 创建 TextInput 组件，不设置字体
    let mut input = TextInput::new()
        .with_placeholder("请输入内容...".to_string());

    println!("1. 创建 TextInput，未设置字体");
    println!("   文本内容: {:?}", input.get_text());
    println!("   占位符: {:?}", input.placeholder);
    println!("   字体状态: {:?}", input.font.is_some());

    // 测试 get_or_load_font
    println!("\n2. 调用 get_or_load_font() - 首次会加载默认字体...");
    match input.get_or_load_font() {
        Ok(font) => {
            println!("   ✓ 字体加载成功！");
            println!("   字体家族: {:?}", font.family);
            println!("   字体大小: {:?}", font.size);
            println!("   字体数据: {:?}", font.data.is_some());
        }
        Err(e) => {
            println!("   ✗ 字体加载失败: {}", e);
            println!("   提示: 请确保在 assets/ 目录下有 msyh.ttc 字体文件");
            println!("         或者在 Windows 系统默认字体目录中有该字体");
        }
    }

    // 测试文本编辑功能
    println!("\n3. 测试文本编辑功能:");
    input.set_text("Hello, 世界!".to_string());
    println!("   设置文本: {:?}", input.get_text());

    input.insert_char('你');
    input.insert_char('好');
    println!("   插入字符: {:?}", input.get_text());

    input.move_cursor_left();
    input.delete_char();
    println!("   删除字符: {:?}", input.get_text());

    println!("\n=== 示例完成 ===");
}
