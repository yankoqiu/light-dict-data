# 轻词离线词典

这里提供[轻词](https://github.com/yankoqiu/light-dict)可直接读取的 SQLite 英英词典，以及牛津、韦氏和剑桥三部英汉双解词典的原始下载文件。日常查词建议先选 Open English Wordnet。两版 WordNet 的释义有重叠，可按需安装。韦氏历史版适合查阅较早的英文文本，部分词义已过时或缺失。

[下载词典](https://github.com/yankoqiu/light-dict-data/releases/latest) · [英英词典清单](manifest.json) · [英汉双解清单](bilingual.json) · [来源与许可](licenses/)

| 词典 | 词头数 | 数据与许可 |
| --- | ---: | --- |
| Open English Wordnet 2026 | 128,063 | [标准版 WNDB](https://en-word.net/downloads)，[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)，[原始声明](licenses/oewn-2026.txt) |
| WordNet 3.1 | 148,897 | [WNDB 原包](https://wordnetcode.princeton.edu/wn3.1.dict.tar.gz)，[使用条款](https://wordnet.princeton.edu/license-and-commercial-use)，[原始声明](licenses/wordnet.txt) |
| 韦氏英英词典（历史版） | 102,217 | [Matt Reagan 转录项目](https://github.com/matthewreagan/WebstersEnglishDictionary/tree/6fb9c92420c3a323e74ffb9d577409f4431cc42a#license)，[GPL 2.0 与转换说明](licenses/webster.txt) |

在轻词「我的词典 → 补充资料」里下载韦氏历史版。这一版只含英文释义，与下方的韦氏高阶英汉双解词典可同时使用。

## 可选的离线语音包

在轻词的「设置 → 语音服务」选择 Kokoro 下载。美式、英式和普通话各有男女两种音色可选。朗读在本机完成，模型按需加载。使用系统语音或自定义语音 API 时无需下载。

[下载模型和词表](https://github.com/yankoqiu/light-dict-data/releases/tag/voices-v1.0) · [语音包清单](voices.json) · [Apache 2.0 许可](licenses/kokoro.txt)

该包从 [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx/releases/tag/tts-models) 的 Kokoro v1.0 INT8 中提取 [hexgrad/Kokoro-82M](https://huggingface.co/hexgrad/Kokoro-82M) 的量化模型、音色、词表和文本规范化文件，保留上游 README 和许可证。模型文件内容未修改。可使用 `scripts/voices.ps1` 校验上游压缩包并重新打包到 `dist`。模型包约 119 MB，不含可执行程序。

轻词还会从上游 GitHub Releases 单独下载 [eSpeak NG 发音数据](https://github.com/k2-fsa/sherpa-onnx/releases/tag/tts-models) 与 [sherpa-onnx v1.13.8 CPU 运行组件](https://github.com/k2-fsa/sherpa-onnx/releases/tag/v1.13.8)。全部文件经大小与 SHA-256 校验后在本机安装。按系统和处理器架构不同，总下载量约 135 到 138 MB。

## 英汉双解词典

牛津、韦氏和剑桥三部英汉双解词典的原始 MDX、MDD 或 ZIP 文件由 [bilingual.json](bilingual.json) 记录，随每个版本发布。文件来自 FreeMdict 的第三方分享，未作修改，版权归各出版方所有。本项目未获得出版方授权或许可，请在确认自己有权使用后下载。相关说明见[牛津语言数据](https://languages.oup.com/products/dictionary-language-datasets/)、[韦氏 API 条款](https://dictionaryapi.com/info/terms-of-service)、[剑桥数据许可](https://dictionary.cambridge.org/license)和[文件声明](licenses/bilingual.txt)。

| 词典 | 版本 | 发布文件 |
| --- | --- | --- |
| 牛津高阶英汉双解词典 | 第 9 版 · 含配套插图 | `oxford.zip`（内含 MDX 和 MDD） |
| 韦氏高阶英汉双解词典 | 高阶双解 · 含配套插图 | `merriam-webster.mdx`、`merriam-webster.mdd` |
| 剑桥英汉词典 | 高阶第 3 版 · 简体 | `cambridge.mdx` |

在轻词的「我的词典 → 常用词典」中选择对应词典下载。轻词会从本仓库的 Release 获取文件，核对大小和校验值后在本机建立索引；牛津和韦氏的下载大小包含配套插图。

### 导入自己的副本

在「我的词典 → 自备词典」中，按实际来源选择[导入位置](imports.json)。请自行提供有权使用的文件。

| 选择来源 | 支持的本机文件 |
| --- | --- |
| 牛津高阶英汉双解词典 | MDX 或 UTF-8 CSV |
| 韦氏高阶英汉双解词典 | MDX 或 UTF-8 CSV |
| 剑桥英汉词典 | MDX 或 UTF-8 CSV |
| 其他自备词典 | 个人词表或[轻词原创英汉示例](samples/README.md) |

选中 MDX 主文件后，轻词会读取同目录同名 MDD 中每条释义引用的首张 PNG 或 JPEG 插图。词条仅在本机建立索引。首次体验可以下载[示例 MDX](https://raw.githubusercontent.com/yankoqiu/light-dict-data/main/samples/light-dict.mdx) 和[配套 MDD](https://raw.githubusercontent.com/yankoqiu/light-dict-data/main/samples/light-dict.mdd)，在「其他自备词典」里导入并查询 `wing`。

本地导入支持无需口令的 MDX 文字词条，不执行脚本或加载外部网页。发布文件清单与自备词典导入清单分开维护。更新导入名称时，将 `imports.json` 同步到应用的 `data/imports.json`。

## 下载与校验

在轻词的「我的词典」中选择下载。手动下载时，选择 Release 中以 `.sqlite.zip` 结尾的文件，或 `bilingual.json` 中列出的英汉双解原始文件。同一版本的 `checksums.sha256` 列出全部附件和清单的 SHA-256。可用 PowerShell 的 `Get-FileHash 文件名 -Algorithm SHA256` 核对。解压后还可以用清单中的 `databaseSha256` 检查数据库。

每个 `.sqlite.zip` 包含一份 SQLite 和一份 `LICENSE.txt`。同一份声明也在数据库的 `license` 表中。词头数按大小写区分，同一词头的多个义项合并为一条。WordNet 转换保留英文释义和示例文本，增加词性标记、检索索引和常见拼写变体。原始数据中的语义关系网络未纳入此查词索引。韦氏历史版将 JSON 词头与释义转换成 SQLite，增加拼写变体。每次发布同时提供 `webster.source.zip`，包含原始 `dictionary_compact.json` 及许可，可用清单的 `sourceSha256` 核对解压后的 JSON。

## 构建与发布

安装 Rust 工具链、curl 和 tar，在仓库根目录运行以下命令。复现旧版时先检出对应的 Git 标签，并使用该标签的版本号。

```sh
cargo test --locked
cargo run --locked -- 2027.01.01
```

构建程序从各词库上游获取数据，复用 `sources/` 中校验通过的缓存。原包的 SHA-256 固定在 [src/main.rs](src/main.rs) 中。核对词头数、样词查询和 SQLite 完整性后，程序生成 `manifest.json`、`bilingual.json`、`licenses/`、`dist/*.sqlite.zip`、`dist/webster.source.zip`、`dist/` 中的英汉双解原始文件和 `dist/checksums.sha256`。Git 只跟踪构建代码、清单和说明。

1. 更新数据时，先核对上游再分发条款、原包和预期词头数。使用新的版本号重新构建，保留历史版本。
2. 审阅并提交清单、许可和代码，推送到 `main`。在已登录 GitHub CLI 的 PowerShell 中运行 `./scripts/draft.ps1` 创建草稿。
3. 检查草稿附件和说明，发布后匿名下载并验证。将已验证的 `manifest.json` 同步到轻词的 `data/releases.json`，将 `bilingual.json` 同步到轻词的 `data/bilingual.json`，运行应用端下载和备用来源测试。

## 数据署名

Open English Wordnet 2026 Copyright 2026 by the Open English Wordnet team. WordNet 3.1 Copyright 2011 by Princeton University. All rights reserved.

韦氏历史版源自 Project Gutenberg 的英文原文，Matt Reagan 将其转为 JSON。该 JSON 及其 SQLite 转换版采用 [GNU GPL 第 2 版](licenses/GPL-2.0.txt)，完整数据及转换代码随版本提供。

英汉双解词典的 MDX、MDD 和 ZIP 文件由 FreeMdict 上的第三方分享提供，未作修改。牛津高阶英汉双解词典、韦氏高阶英汉双解词典和剑桥英汉词典的版权归各出版方所有。本项目未获得出版方授权或许可，不提供使用保证，详见[文件声明](licenses/bilingual.txt)。

以上为轻词项目制作的格式转换版。各词典保留原作者的版权和许可，分发时请随附对应的完整声明。
