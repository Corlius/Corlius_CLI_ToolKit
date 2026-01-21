#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
将代码文件夹转换为Markdown文档
"""

import os
import sys
from pathlib import Path


# 支持的代码文件扩展名和对应的语言
CODE_EXTENSIONS = {
    '.py': 'python',
    '.js': 'javascript',
    '.ts': 'typescript',
    '.jsx': 'jsx',
    '.tsx': 'tsx',
    '.java': 'java',
    '.cpp': 'cpp',
    '.c': 'c',
    '.h': 'c',
    '.hpp': 'cpp',
    '.cs': 'csharp',
    '.go': 'go',
    '.rs': 'rust',
    '.rb': 'ruby',
    '.php': 'php',
    '.swift': 'swift',
    '.kt': 'kotlin',
    '.scala': 'scala',
    '.sh': 'bash',
    '.bash': 'bash',
    '.zsh': 'zsh',
    '.fish': 'fish',
    '.r': 'r',
    '.sql': 'sql',
    '.html': 'html',
    '.css': 'css',
    '.scss': 'scss',
    '.less': 'less',
    '.json': 'json',
    '.yaml': 'yaml',
    '.yml': 'yaml',
    '.xml': 'xml',
    '.md': 'markdown',
    '.tex': 'latex',
    '.bib': 'bibtex',
    '.sty': 'latex',
    '.cls': 'latex',
    '.bbl': 'latex', 
    '.pl': 'perl',
    '.lua': 'lua',
    '.vim': 'vim',
    '.gradle': 'gradle',
    '.maven': 'maven',
    '.dockerfile': 'dockerfile',
    '.makefile': 'makefile',
}


def generate_file_tree(folder_path, prefix="", is_last=True):
    """生成ASCII文件树结构"""
    folder_path = Path(folder_path)
    tree_lines = []
    
    def add_tree_line(path, prefix, is_last):
        """添加单行文件树"""
        name = path.name
        connector = "└── " if is_last else "├── "
        tree_lines.append(f"{prefix}{connector}{name}")
        
        if path.is_dir():
            # 获取目录内容并排序
            try:
                children = []
                for child in path.iterdir():
                    # 跳过隐藏文件和特定目录
                    if not child.name.startswith('.') and child.name not in ['__pycache__', 'node_modules']:
                        children.append(child)
                
                # 按目录优先，然后按名称排序
                children.sort(key=lambda x: (not x.is_dir(), x.name.lower()))
                
                for i, child in enumerate(children):
                    is_child_last = i == len(children) - 1
                    child_prefix = prefix + ("    " if is_last else "│   ")
                    add_tree_line(child, child_prefix, is_child_last)
            except PermissionError:
                pass
    
    # 添加根目录
    tree_lines.append(folder_path.name + "/")
    
    # 处理根目录内容
    try:
        children = []
        for child in folder_path.iterdir():
            if not child.name.startswith('.') and child.name not in ['__pycache__', 'node_modules']:
                children.append(child)
        
        children.sort(key=lambda x: (not x.is_dir(), x.name.lower()))
        
        for i, child in enumerate(children):
            is_child_last = i == len(children) - 1
            add_tree_line(child, "", is_child_last)
    except PermissionError:
        tree_lines.append("[权限不足，无法读取目录内容]")
    
    return "\n".join(tree_lines)


def get_language_from_extension(file_path):
    """根据文件扩展名获取语言类型"""
    ext = Path(file_path).suffix.lower()
    return CODE_EXTENSIONS.get(ext, 'text')


def should_process_file(file_path):
    """判断文件是否应该被处理"""
    # 排除常见的非代码文件和隐藏文件
    skip_patterns = ['.git', '__pycache__', 'node_modules', '.DS_Store', '.env']
    file_name = Path(file_path).name
    
    if file_name.startswith('.'):
        return False
    
    for pattern in skip_patterns:
        if pattern in file_path:
            return False
    
    # 只处理有扩展名的代码文件
    ext = Path(file_path).suffix.lower()
    return ext in CODE_EXTENSIONS


def scan_code_files(folder_path):
    """扫描文件夹中的所有代码文件"""
    code_files = []
    
    for root, dirs, files in os.walk(folder_path):
        # 跳过某些目录
        dirs[:] = [d for d in dirs if d not in ['.git', '__pycache__', 'node_modules', '.venv', 'venv']]
        
        for file in files:
            file_path = os.path.join(root, file)
            if should_process_file(file_path):
                code_files.append(file_path)
    
    return sorted(code_files)


def read_file_safely(file_path, max_size=1024*1024):
    """安全地读取文件内容"""
    try:
        # 检查文件大小
        file_size = os.path.getsize(file_path)
        if file_size > max_size:
            return f"[文件过大: {file_size / 1024 / 1024:.2f} MB，已跳过]"
        
        with open(file_path, 'r', encoding='utf-8') as f:
            return f.read()
    except UnicodeDecodeError:
        try:
            with open(file_path, 'r', encoding='latin-1') as f:
                return f.read()
        except Exception as e:
            return f"[无法读取文件: {str(e)}]"
    except Exception as e:
        return f"[读取文件出错: {str(e)}]"


def generate_markdown(folder_path):
    """生成Markdown文档"""
    folder_path = os.path.abspath(folder_path)
    
    if not os.path.isdir(folder_path):
        print(f"错误: '{folder_path}' 不是一个有效的文件夹")
        return False
    
    # 扫描所有代码文件
    code_files = scan_code_files(folder_path)
    
    if not code_files:
        print(f"警告: 在 '{folder_path}' 中没有找到任何代码文件")
        return False
    
    print(f"找到 {len(code_files)} 个代码文件")
    
    # 生成文件树
    print("正在生成文件树结构...")
    file_tree = generate_file_tree(folder_path)
    
    # 生成Markdown内容
    md_content = []
    md_content.append("# 代码文件清单\n\n")
    md_content.append(f"**项目名称**: {os.path.basename(folder_path)}\n")
    md_content.append(f"**总计**: {len(code_files)} 个代码文件\n\n")
    
    # 添加文件树结构
    md_content.append("## 📁 项目结构\n\n")
    md_content.append("```\n")
    md_content.append(file_tree)
    md_content.append("\n```\n\n")
    
    md_content.append("---\n\n")
    md_content.append("## 📄 代码文件内容\n\n")
    
    for i, file_path in enumerate(code_files, 1):
        # 计算相对路径
        relative_path = os.path.relpath(file_path, folder_path)
        
        # 获取文件扩展名对应的语言
        language = get_language_from_extension(file_path)
        
        # 添加文件标题和路径
        md_content.append(f"## {i}. {relative_path}\n\n")
        
        # 读取文件内容
        file_content = read_file_safely(file_path)
        
        # 添加代码块
        md_content.append(f"```{language}\n")
        md_content.append(file_content)
        md_content.append("\n```\n\n")
        md_content.append("---\n\n")
    
    # 写入code.md文件
    output_path = os.path.join(folder_path, 'code.md')
    try:
        with open(output_path, 'w', encoding='utf-8') as f:
            f.writelines(md_content)
        print(f"成功! 文档已创建: {output_path}")
        return True
    except Exception as e:
        print(f"错误: 无法写入文件 '{output_path}': {str(e)}")
        return False


def main():
    """主函数"""
    if len(sys.argv) > 1:
        # 使用命令行参数
        folder_path = sys.argv[1]
    else:
        # 交互式输入
        folder_path = input("请输入要转换的文件夹路径: ").strip()
        if not folder_path:
            print("错误: 文件夹路径不能为空")
            sys.exit(1)
    
    success = generate_markdown(folder_path)
    sys.exit(0 if success else 1)


if __name__ == '__main__':
    main()
