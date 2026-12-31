# 轻词原创英汉示例

四个词头和一张羽翼图，供试用本机导入。英文和中文释义为轻词示例编写，插图取自[应用图标](https://github.com/yankoqiu/light-dict/blob/main/assets/wing.png)。不包含第三方词典正文。

1. 把 [light-dict.mdx](https://raw.githubusercontent.com/yankoqiu/light-dict-data/main/samples/light-dict.mdx) 和 [light-dict.mdd](https://raw.githubusercontent.com/yankoqiu/light-dict-data/main/samples/light-dict.mdd) 保存在同一目录，保持文件同名。
2. 在轻词中打开「我的词典 → 自备词典 → 其他自备词典」，点击「导入」并选中 MDX。该功能需要包含本地导入界面的版本。
3. 查询 `wings` 可跳转到 `wing`。点「展开全部」查看配套插图。输入「翅膀」也能反查英文。
4. 只需文本时可改用 [light-dict.csv](light-dict.csv)。CSV 包含四个词头，不带图片或跳转。已导入同一来源时，请先从浏览页移除旧索引。

在资源仓库根目录运行 `cargo run --locked --example sample` 可以重新生成这些文件。自备词典请保存在仓库之外。
