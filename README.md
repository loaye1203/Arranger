<h1 align="center">Arranger</h1>

> [!IMPORTANT]
> **[MITNC-1.0 · MIT + NO CLAUDE](LICENSE)**
>
> 本项目不向 Anthropic 及许可证第 2 条列明的其他主体授权。独立用户仍可依照条款使用、修改、分发和商用。
>
> Anthropic [宣布](https://www.anthropic.com/news/expanding-safeguards-ai-research)将从下一代 Claude Opus 起限制公众使用该模型开展大语言模型预训练研究，却对自家内部研究模型豁免。
>
> **我们反对这种双重标准。安全规则也该约束制定规则的人。**

<p align="center"><strong>用毫米绘图，为多页文档排版。</strong></p>

<p align="center">
  <a href="https://github.com/loaye1203/Arranger/releases/download/v0.1.1/Arranger-v0.1.1-windows-x64.zip"><strong>下载 0.1.1 · Windows x64</strong></a>
  · <a href="https://github.com/loaye1203/Arranger/releases/tag/v0.1.1">0.1.1 Release 与校验文件</a>
  · <a href="https://github.com/loaye1203/Arranger/releases/download/v0.1.0/Arranger-v0.1.0-ocr-windows-x64.zip">0.1.0 离线 OCR 扩展版</a>
  · <a href="#从源码构建">从源码构建</a>
</p>

<p align="center">
  <a href="docs/images/arranger-workspace.png"><img src="docs/images/arranger-workspace.png" width="960" alt="Arranger 的 Windows 工作区，显示几何构图、左侧绘图工具、毫米标尺和右侧属性与对象面板"></a>
</p>

Arranger 是一款源码公开、在本地运行的二维矢量编辑器。你可以直接在画布上绘制和排版，也可以在属性面板里按毫米输入位置与尺寸。每一页都有自己的尺寸，同一份文档可以同时包含图形、文字和图片。它适合制作需要按实际尺寸绘制的矢量图、图文版面和多页文档。

编辑中的文件保存为 `.arranger`。需要交付时，可以导出 PDF、SVG、PNG，或在兼容范围内与 CorelDRAW 交换 CDR 14 / 21 文件。

## Mac 0.1.2 RC2 候选版 · Apple Silicon

[下载 DMG](https://github.com/loaye1203/Arranger/raw/refs/heads/codex/macos-v0.1.2-rc2/delivery/macos/Arranger-v0.1.2-rc.2-macos-arm64.dmg) · [SHA-256 校验值](delivery/macos/SHA256SUMS.txt)

本版同步了旧版 CDR14 对象编号和混合字体文字导入修复，随包提供 MITNC-1.0 许可。打开镜像，将 Arranger.app 拖到“应用程序”。升级前请保存文档并退出旧版。此候选版使用本地临时签名，未经 Apple 公证。镜像附示例、接口手册和 JSON Schema。

在“导出”菜单中选择 PLT 或 WMF，可输出当前页或仅输出选中对象。文字自动转曲。PLT 输出单笔轮廓，WMF 保留填充并按粗细输出画笔或轮廓。详见[打标接口](docs/AGENT_INTERFACE_MANUAL.md#二维打标导出)。生产设备尚未验证，使用前请核对尺寸和走线。

## Windows 0.1.2 候选版

下列 Windows 候选包早于本次 Mac 打标更新。

[下载安装包](https://github.com/loaye1203/Arranger/raw/refs/heads/codex/windows-v0.1.2-rc1/delivery/windows/Arranger-v0.1.2-rc.1-windows-x64-setup.exe) · [下载便携包](https://github.com/loaye1203/Arranger/raw/refs/heads/codex/windows-v0.1.2-rc1/delivery/windows/Arranger-v0.1.2-rc.1-windows-x64.zip) · [SHA-256](delivery/windows/SHA256SUMS.txt)

本分支提供 Windows x64 候选版，程序版本号为 0.1.2，尚未签名。含图片的文档共享图片数据，批量编辑在提交前统一校验全文档。每份文档最多撤销 100 步。安装版提供开始菜单和 .arranger 文件关联，可选将 Arranger 加入 .cdr 的打开方式。

稳定版仍为 0.1.1。使用候选版前，请保留原稿副本。

## 版本选择

- **0.1.1 Windows x64** 便携版附带中文功能与接口手册，以及与程序内嵌清单一致的 JSON Schema。
- **0.1.0** 原版与离线 OCR 扩展版都可从 [0.1.0 Release](https://github.com/loaye1203/Arranger/releases/tag/v0.1.0) 下载。OCR 扩展用于识别图中文字、转绘和按量拼版，扩展包内含模型和 Python 库，需要本机已有带 Tkinter 的 Python 3.14 x64。

## 图形、节点和文字

<table>
  <tr>
    <td width="50%">
      <a href="docs/images/geometry-study.png"><img src="docs/images/geometry-study.png" width="420" alt="深蓝底上的行星、月亮、星点和椭圆轨道"></a><br>
      <strong>几何构图</strong><br>
      用矩形、椭圆、填色和描边组合出一页矢量图形。
    </td>
    <td width="50%">
      <a href="docs/images/typography-study.png"><img src="docs/images/typography-study.png" width="420" alt="中英文沿圆形路径排列的白底文字排版示例"></a><br>
      <strong>文字沿路径</strong><br>
      同一行可以混排中英文，文字和导向路径都保留为可编辑对象。
    </td>
  </tr>
  <tr>
    <td width="50%">
      <a href="docs/images/edit-path-nodes.png"><img src="docs/images/edit-path-nodes.png" width="420" alt="编辑器选中轨道的节点和切线，右侧显示毫米位置、尺寸和描边属性"></a><br>
      <strong>节点与精确尺寸</strong><br>
      在画布上调整曲线节点和切线，或直接输入对象的位置、宽高与旋转。
    </td>
    <td width="50%">
      <a href="docs/images/edit-path-text.png"><img src="docs/images/edit-path-text.png" width="420" alt="在 Arranger 文字工具中选中沿轨道排布的中英文，右侧对象列表同步高亮"></a><br>
      <strong>在版面里改字</strong><br>
      在画布上编辑文字，使用工具栏调整字体、字号和对齐方式。
    </td>
  </tr>
</table>

除了绘图和文字，Arranger 也支持图片裁剪，以及对象编组、对齐与分布。上面的两页来自 Windows 便携包附带的 `samples/vector-study.arranger`。打开它，可以试着移动轨道、修改行星填色，或者编辑圆弧上的文字。

## 保存原稿，按用途交付

- **.arranger 原稿**保留页面、对象、文字和资源，适合日常编辑和后续修改。
- **PDF**可以输出全部页面、当前页或指定页码范围，每页保留原有的毫米尺寸。
- **SVG 和 PNG**分别用于交换矢量图形和输出位图。
- **CDR 14 / 21**用于兼容范围内的 CorelDRAW 文件交换。保编辑导出保留可表示的对象结构和活文字，文字排版仍取决于接收端的字体与排版行为。保外观副本会把文字转为曲线。导出前会检查所选版本能否表示文档内容。

<p align="center">
  <a href="docs/images/multipage-pdf-export.png"><img src="docs/images/multipage-pdf-export.png" width="780" alt="Arranger 的 PDF 导出窗口，提供全部页面、当前页和页码范围三种选项"></a>
</p>

## 快速上手

1. 下载并完整解压 Windows x64 便携包，打开其中的 `Arranger` 文件夹，双击 `START-ARRANGER.cmd`。
2. 在「文件 → 打开」中选择 `samples/vector-study.arranger`，用底部的页码控件在两页之间切换。
3. 修改一个对象，把自己的版本另存为 `.arranger`，再通过「导出 → PDF」输出两页。样稿目录附有对应的参考 PDF。

Windows 程序未签名。Apple Silicon 的候选镜像见上方下载区。

## Agent 操作接口

解压后，在 `arranger.exe` 和 `arranger-headless.exe` 旁边打开 [AGENT_INTERFACE_MANUAL.md](docs/AGENT_INTERFACE_MANUAL.md)，按功能查找请求命令、编辑操作和桌面没有对应按钮的能力。`api-v1.schema.json` 是机器可读的接口清单。在 PowerShell 运行 `.\arranger-headless.exe describe` 可读取当前程序内嵌的清单。

新增或变更后台命令、编辑操作、参数或独立入口时，请在同一次变更中更新 [手册](docs/AGENT_INTERFACE_MANUAL.md) 和 [JSON Schema](docs/api-v1.schema.json)。发布脚本会核对手册的命令与操作目录，以及随包 Schema 与程序 `describe` 的一致性。

## 从源码构建

Arranger 使用 Rust，桌面编辑器和命令行工具共享编辑与导出内核。命令行可通过 JSONL 请求创建文档、批量编辑对象或导出文件。仓库里的 [双页示例生成器](examples/v1_design.py) 使用同一套接口。

构建需要 Rust 1.99 或更新版本。Windows x64 需要 MSVC C++ Build Tools 和 Windows SDK，Apple Silicon macOS 需要 Xcode Command Line Tools。首次构建会获取锁定的依赖与 Skia 构建所需的库。

```sh
cargo build --workspace --release --locked
cargo run --locked -p arranger --bin arranger -- gui
cargo run --locked -p arranger --bin arranger -- describe
```

只构建命令行版可运行 `cargo build --release --locked -p arranger --no-default-features`。首次运行测试前在仓库根目录创建 `artifacts`，再执行 `cargo test --workspace --locked`。部分文字测试需要测试名称指定的系统字体。

[功能与接口手册](docs/AGENT_INTERFACE_MANUAL.md) · [命令协议](docs/API.md) · [JSON Schema](docs/api-v1.schema.json) · [测试样本说明](docs/TEST_FIXTURES.md) · [问题反馈](https://github.com/loaye1203/Arranger/issues)

### 构建 Windows 候选包

用 0.1.1 的公开便携 ZIP 作模板，保留公开样稿和启动脚本。先构建无界面版并将其复制到 artifacts/bin/arranger-headless.exe，再构建桌面版并复制到 artifacts/bin/arranger.exe。运行以下命令。安装包编译需要 Inno Setup 6 的 ISCC.exe 和 [简体中文语言文件](https://jrsoftware.org/inno-setup/translations)，将 ChineseSimplified.isl 放在编译器的 Languages 目录。首次离线构建前可联网执行 cargo fetch --locked 补齐缓存。

~~~powershell
python scripts/package_windows.py --template Arranger-v0.1.1-windows-x64.zip --runtime-dir artifacts/bin --output dist
Expand-Archive -LiteralPath dist/Arranger-v0.1.2-windows-x64.zip -DestinationPath dist
./scripts/build-windows-installer.ps1 -Portable dist/Arranger
~~~

## 许可证

项目自有源码采用 [MIT + NO CLAUDE 许可证（MITNC-1.0）](LICENSE)。该许可证不向 Anthropic, PBC 及第 2 条所列的其他排除方授予许可。其他用户仍可依照许可条款使用、修改、分发和商用。由于存在针对特定主体的限制，本项目不符合 OSI 的开源定义。

已发布版本和安装包沿用各自随附的许可条款。第三方组件、图标和内置界面字体的许可见 [NOTICE](NOTICE) 与 [第三方许可目录](docs/third-party-licenses)。

