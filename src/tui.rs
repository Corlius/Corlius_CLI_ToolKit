use anyhow::Result;
use console::{Key, Style, Term};

use crate::config::{Config, Tool};

/// 显示交互式 TUI 菜单
pub fn show_menu(config: &Config) -> Result<Option<&Tool>> {
    let groups = config.tools_by_category();
    let term = Term::stdout();

    // 1. 准备数据并计算对齐宽度
    let mut items: Vec<String> = Vec::new();
    let mut tool_refs: Vec<Option<&Tool>> = Vec::new();
    let mut selectable: Vec<bool> = Vec::new();

    // 按 config.toml 中的类别顺序排列
    let categories: Vec<&String> = config.categories.iter().filter(|c| groups.contains_key(&c.name)).map(|c| &c.name).collect();

    // 计算工具名称和类型标签的最大宽度以进行对齐
    let mut max_name_len = 0;
    let mut max_type_len = 0;
    for tools in groups.values() {
        for tool in tools {
            max_name_len = max_name_len.max(tool.name.len());
            max_type_len = max_type_len.max(tool.tool_type.label().len());
        }
    }

    for category in categories {
        let tools = &groups[category];
        let category_emoji = config.get_category_emoji(category);

        // 类别标题（不可选择）
        items.push(format!("{} {}", category_emoji, category));
        tool_refs.push(None);
        selectable.push(false);

        // 该类别中的工具（可选择）
        for tool in tools {
            let tag = format!("[{}]", tool.tool_type.label());
            let item = format!(
                "    {} {:<width_name$}  {:<width_tag$}  {}",
                tool.tool_type.icon(),
                tool.name,
                tag,
                tool.description,
                width_name = max_name_len,
                width_tag = max_type_len + 2
            );
            items.push(item);
            tool_refs.push(Some(*tool));
            selectable.push(true);
        }
    }

    // 2. 交互式选择循环
    let mut query = String::new();
    let mut cursor = selectable.iter().position(|&s| s).unwrap_or(0);

    // 隐藏光标以使 TUI 更整洁
    term.hide_cursor()?;

    let result = loop {
        // 重绘提示和查询内容
        let prompt_style = Style::new().cyan().bold();
        term.write_line(&format!(
            "{} {} (Type to search, ↑/↓ to move, Enter to run)",
            prompt_style.apply_to("Search:"),
            query
        ))?;

        // 根据查询过滤项目
        let filtered_indices: Vec<usize> = if query.is_empty() {
            (0..items.len()).collect()
        } else {
            (0..items.len())
                .filter(|&i| selectable[i] && fuzzy_match(&items[i], &query))
                .collect()
        };

        // 如果列表发生变化，且光标越界或指向不可选项目，则调整光标
        if !filtered_indices.is_empty() && !filtered_indices.contains(&cursor) {
            cursor = filtered_indices[0];
        }

        // 绘制项目
        for &idx in &filtered_indices {
            let item = &items[idx];
            if idx == cursor {
                // 选中行的背景颜色
                let style = Style::new().on_blue().white().bold();
                term.write_line(&format!("> {}", style.apply_to(item)))?;
            } else {
                term.write_line(&format!("  {}", item))?;
            }
        }

        if filtered_indices.is_empty() {
            term.write_line("  (No matches)")?;
        }

        term.flush()?;

        // 计算写入的总行数（提示 + 项目 + 可能的 "无匹配" 提示）
        let last_height =
            1 + filtered_indices.len() + if filtered_indices.is_empty() { 1 } else { 0 };

        let key = term.read_key()?;

        // 清除刚才打印的行
        term.clear_last_lines(last_height)?;

        match key {
            Key::ArrowUp => {
                if !filtered_indices.is_empty() {
                    let pos = filtered_indices
                        .iter()
                        .position(|&i| i == cursor)
                        .unwrap_or(0);
                    let mut next_pos = pos;
                    loop {
                        if next_pos == 0 {
                            next_pos = filtered_indices.len() - 1;
                        } else {
                            next_pos -= 1;
                        }
                        let next_idx = filtered_indices[next_pos];
                        if selectable[next_idx] {
                            cursor = next_idx;
                            break;
                        }
                        if next_pos == pos {
                            break;
                        }
                    }
                }
            }
            Key::ArrowDown => {
                if !filtered_indices.is_empty() {
                    let pos = filtered_indices
                        .iter()
                        .position(|&i| i == cursor)
                        .unwrap_or(0);
                    let mut next_pos = pos;
                    loop {
                        next_pos = (next_pos + 1) % filtered_indices.len();
                        let next_idx = filtered_indices[next_pos];
                        if selectable[next_idx] {
                            cursor = next_idx;
                            break;
                        }
                        if next_pos == pos {
                            break;
                        }
                    }
                }
            }
            Key::Char(c) => {
                query.push(c);
                // 输入字符后，尝试寻找第一个匹配项
                let new_filtered: Vec<usize> = (0..items.len())
                    .filter(|&i| selectable[i] && fuzzy_match(&items[i], &query))
                    .collect();
                if !new_filtered.is_empty() {
                    cursor = new_filtered[0];
                }
            }
            Key::Backspace => {
                query.pop();
                // 如果查询变为空，或者退格后，根据需要更新光标
            }
            Key::Enter => {
                if !filtered_indices.is_empty() && selectable[cursor] {
                    break Ok(tool_refs[cursor]);
                }
            }
            Key::Escape => {
                break Ok(None);
            }
            _ => {}
        }
    };

    term.show_cursor()?;
    result
}

/// 简单模糊匹配：查询中的所有字符必须按顺序出现在文本中
fn fuzzy_match(text: &str, query: &str) -> bool {
    let text = text.to_lowercase();
    let query = query.to_lowercase();
    let mut it = text.chars();
    for c in query.chars() {
        match it.find(|&x| x == c) {
            Some(_) => (),
            None => return false,
        }
    }
    true
}

/// 打印按类别分组的工具列表
pub fn print_list(config: &Config) {
    let groups = config.tools_by_category();

    let header_style = Style::new().bold().cyan();
    let name_style = Style::new().bold().green();
    let type_style = Style::new().dim();

    // 按 config.toml 中的类别顺序排列
    let categories: Vec<&String> = config.categories.iter().filter(|c| groups.contains_key(&c.name)).map(|c| &c.name).collect();

    for category in categories {
        let tools = &groups[category];

        println!("\n{}", header_style.apply_to(format!("[{}]", category)));

        for tool in tools {
            let type_label = match tool.tool_type {
                crate::config::ToolType::Rust => "Rust",
                crate::config::ToolType::Shell => "Shell",
                crate::config::ToolType::Python => tool.interpreter.as_deref().unwrap_or("Python"),
            };

            println!(
                "  - {} : {} {}",
                name_style.apply_to(&tool.name),
                type_style.apply_to(format!("({})", type_label)),
                tool.description
            );
        }
    }
    println!();
}
