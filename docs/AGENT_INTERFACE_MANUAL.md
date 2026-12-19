# Arranger 功能与接口手册

给通过命令行或本机连接操作 Arranger 的 Agent。先按用户意图查功能，再按本手册选接口；看到的按钮只代表桌面提供的入口。本文以 0.1.2 候选版的核心为核对基线，覆盖 **27 个请求命令、24 个编辑操作、6 种对象**。连接新版时可用实际程序的 `describe` 查看版本支持范围。

## 随程序发布的位置

Mac 打标候选版的命令行程序位于 `Arranger.app/Contents/MacOS/arranger-bin`。下文打标接口适用于该版本，早期 Windows 候选包请以 `describe` 为准。

Windows ZIP 完整解压后，本文和 api-v1.schema.json 位于两个 EXE 旁边。由源码构建的 macOS 安装镜像也会带上这两份文件。安装后可通过 Arranger.app 的「显示包内容」进入 Contents/Resources 查找。命令行运行 describe 可读取该程序内嵌的 Schema，随包 JSON 与它一致。

## 先找功能

| 要做的事 | 操作入口 | 入口情况 |
| --- | --- | --- |
| 检查版本、文档会话、对象列表和文件绑定 | `describe`、`documents`、`snapshot` | API 可直接取得机器可读数据 |
| 查精确对象边界、裁剪来源、路径节点、字形和实际字体 | `object_get`、`path_get`、`text_measure` | 界面只显示部分结果；完整数据从 API 查询 |
| 平移、旋转、缩放、剪切变形、镜像 | `object_update.patch.transform` 或坐标／尺寸补丁 | 桌面有常用变换；API 可设完整六参数矩阵 |
| 让描边在缩放下保持毫米线宽，或使用椭圆笔尖 | `object_update.patch.style.stroke_scale_with_object`、`stroke_fixed_nib` | 后台直接设置；桌面外观面板无对应控件 |
| 改填充、独立透明度、线帽、拐角和 CMYK 通道 | `object_update.patch.style` | 常用颜色、线宽、整体透明度有面板；精确格式及描边参数可走 API |
| 给对象或群组裁剪，撤销裁剪并保留原对象 | `object_update.patch.clip` | 后台直接设置通用矩形／路径裁剪 |
| 把页外对象放进所有页面共用的工作区 | `object_place`；新建对象可用 `page_id: "_workspace"` | 桌面空间编辑触发重判；Agent 可显式调用 |
| 复制整个编组、预先指定每个后代 ID | `object_duplicate` 和 `descendant_ids` | 桌面可复制；后代 ID 映射走 API |
| 加页、改变纸张、排版、对齐和分布 | `page_add`、`page_resize`、同一 `batch` 的坐标操作 | 页面、对齐与分布有桌面入口；批量排版由 Agent 组合原语 |
| 一次替换路径节点、分割指定线段、改变子路径开闭 | `path_set`、`path_split_segment`、`path_subpath_set_closed` | 桌面有节点工具；可按规范化索引批量调用 API |
| 路径并集、交集、差集、异或 | `path_boolean` | 桌面路径菜单与 API |
| 造字、测字、区域换行、沿路径排字和转曲 | `geometry.kind: "text"`、`text_measure`、`text_set_path`、`text_to_path` | 普通文字有桌面控件；创建路径绑定和设置偏移、锚点用 API |
| 上传原图字节、查原像素／SHA／引用、清空未被引用的图像资源 | `resource_put`、`resource_get`、`resource_delete` | 桌面可导入图片；资源级能力从 API 使用 |
| 多步暂存、统一提交或回滚、按版本防止覆盖 | `begin`、`execute`、`commit`、`rollback`、`expected_revision` | 显式事务属于后台接口 |
| 备份恢复、格式适配检查、导出指定页面或整份文档 | `document_recover_backup`、`cdr_recover_backup`、`save_check`、`cdr_preflight`、`export`、`pdf_export`、`cdr_export` | 备份恢复及常用导出有桌面入口；Agent 可读取完整预检结果 |
| 照片临摹、识字和自动重画 | 安装了照片制版组件时调用 `photo_to_plate.py` | 独立功能分支的入口，详见本文末节 |

这里的「后台直接设置」依据 0.1.1 桌面源码。原生菜单、右键和工具栏在系统间的位置会变。遇到菜单找不到或者桌面稿还未保存，优先以结构化接口和实际会话为准。

## 如何连接

| 命令行 | 行为 |
| --- | --- |
| `arranger --help`、`arranger --version` | 读取 CLI 用法和程序版本 |
| `arranger describe` | 返回协议、Schema、对象、能力及错误码。也可在会话中发 `describe` 请求 |
| `arranger run REQUESTS.jsonl` | 同一无界面进程执行 UTF-8 JSONL。文件可换成 `-` 或省略以读取 stdin。每行是独立请求，以退出码 1 报请求失败；`--keep-going` 允许错误后继续读取，仍以 1 报告失败。新跑一次就有新的会话 |
| `arranger serve --endpoint ENDPOINT [--open FILE]` | 创建持续运行的后台会话 |
| `arranger gui --endpoint ENDPOINT [--open FILE] [--data-dir DIR]` | 创建同样的本机接口并打开桌面窗口，需要桌面构建。后台改动提交后由界面显示 |
| `arranger send ENDPOINT REQUEST.json` | 向指定会话发一个 JSON 请求；请求也可以用 `-` 从 stdin 传入。CLI 层或文件错误退出 2 |
| `arranger stop ENDPOINT [--discard]` | 结束实例；有未保存修改或活动写入时默认拒绝。`--discard` 明确允许丢弃 |

`serve`／`gui` 没传文件时，默认会话 `main` 打开 A4 竖页。它们输出 `event: "ready"` 和 endpoint 的绝对路径；记录含本机回环地址、PID 和协议版本。显式指定 endpoint 要用新路径。默认会在启动工作目录下生成 `artifacts/runtime/arranger-PID.json`。IPC 是本机 TCP 上的逐行 JSON，单个请求最大 16 MiB。Agent 操作当前 GUI 文档时使用**那个实例的** endpoint。可先用 `documents` 区分多个文件和会话。

请求信封示例：

```json
{"protocol_version":1,"request_id":"inspect-plate","command":{"type":"object_get","document_id":"main","object_id":"plate"}}
```

命令结果有 `protocol_version`、原样回传的 `request_id` 和 `ok`。成功用 `result`；失败用 `error.code`、`error.message`。事务失败可额外返回从 1 开始的 `failed_operation` 和 `rolled_back`。处理前先核对 `ok`，再读取 `result`。有些预检返回 `ok: true` 和 `can_export: false`，属于正常取得了拒绝报告。

下面的表以 `?` 标记可省略字段。所有名称对应真实 JSON 字段；完整类型、枚举和数值范围参阅 [JSON Schema](api-v1.schema.json)。长度及坐标用毫米，ID 大小写有别，最大 128 个 ASCII 字符，符合 `[A-Za-z_][A-Za-z0-9_.-]{0,127}`。文件读写用本机绝对路径。

## 请求命令

以下各行放在请求的 `command` 对象里，以 `type` 选择。

| `type` | 参数 | 能力与返回 |
| --- | --- | --- |
| `describe` | 无 | 协议、Schema、支持的格式、分类能力和已登记错误码。 |
| `documents` | 无 | 已打开文档清单，含会话 ID、版本、文件绑定、对象计数及修改状态。 |
| `document_new` | `document_id, width_mm, height_mm, unit` | 创建指定尺寸的文档；初始页为 `page-1`，revision 为 0。 |
| `document_open` | `document_id, path` | 读取原生 `.arranger`，保留保存的 revision 并建立路径绑定；已有会话 ID 会冲突。 |
| `document_recover_backup` | `document_id, path` | 从 `.arranger.bak` 或其主文件路径恢复独立的未绑定文档。即使主文件缺失也可检查备份。 |
| `cdr_import` | `document_id, path` | 打开支持的 CDR 14.0／21.0 内容，产生未绑定的可编辑文档及导入告警。 |
| `cdr_recover_backup` | `document_id, path` | 从有效的 `.cdr.bak` 或对应主文件路径恢复成新的未绑定文档。 |
| `document_close` | `document_id, expected_revision, discard_changes?` | 关闭指定文档；未保存修改默认阻止关闭。 |
| `snapshot` | `document_id` | 当前已提交模型、revision、摘要、历史、`saved_path`、`dirty`、`busy` 和告警。完整文档含对象和原始资源。 |
| `object_get` | `document_id, object_id` | 返回 `object`、`bounds_mm`、`active_clips` 与 revision。 |
| `resource_get` | `document_id, resource_id` | 返回原字节和 SHA-256、像素尺寸、原始元数据记录、引用对象列表与数量。 |
| `path_get` | `document_id, object_id` | 返回规范化路径元素、子路径索引和开闭、本地与页面边界、世界矩阵以及填充规则。 |
| `text_measure` | `document_id, object_id` | 返回文字进宽、墨迹边界、行信息、逐字形位置和矩阵、使用的真实字体、告警及溢出状态。 |
| `hit_test` | `document_id, page_id, point_mm` | 对页面坐标 `[x,y]` 几何拾取，结果为命中的顶层对象 ID 或 `null`。 |
| `batch` | `document_id, expected_revision, unit, operations` | 一次执行至少一项 Operation；整体发布，成为一个撤销单元。 |
| `begin` | `document_id, expected_revision, unit, lease_ms?` | 打开独占编辑事务并返回 `transaction_id`。 |
| `execute` | `document_id, transaction_id, operation` | 把一项 Operation 应用到事务暂存；回传受影响的 ID 和告警。 |
| `commit` | `document_id, transaction_id` | 发布整个事务并返回新状态。 |
| `rollback` | `document_id, transaction_id` | 丢弃整个事务的暂存编辑。 |
| `undo` | `document_id, expected_revision` | 撤销一次已提交编辑，返回当前 revision。 |
| `redo` | `document_id, expected_revision` | 重做一次已撤销编辑，返回当前 revision。 |
| `save_check` | `document_id, format` | 检查 `arranger/cdr14/cdr21` 严格源保真能力；接口还会检查当前状态／资源。 |
| `save` | `document_id, expected_revision, path, overwrite?` | 保存或另存 `.arranger`，更新该会话的原生保存绑定。 |
| `export` | `document_id, page_id, format, path, overwrite?, dpi?, object_ids?` | 输出单页 SVG、PNG、PDF、PLT、WMF 或单页 CDR。仅 PLT 和 WMF 支持选区。 |
| `pdf_export` | `document_id, path, page_ids?, expected_revision?, overwrite?, dpi?` | 输出一页或多页 PDF，保存指定顺序、尺寸和空白页。 |
| `cdr_preflight` | `document_id, format?, mode, page_id?` | 验证指定版本和模式下的可导出性，返回 `can_export`、问题、活字／转曲清单和告警。 |
| `cdr_export` | `document_id, path, format?, mode?, page_id?, overwrite?` | 输出 CDR 14.0 或 21.0；显式传入交付模式可选择整份或一页。 |

普通读取与 `snapshot` 查询只看已提交版本。显式事务租约默认 30,000 ms，范围 10～60,000 ms；调用不会续租。工作操作/校验失败时按错误回执确认已回滚，重新查询再尝试。起始 `expected_revision` 来自实际会话；`REVISION_CONFLICT` 表示中间发生了变化。`DOCUMENT_BUSY` 表示编辑或写入正在占用文档。重启或由磁盘重新打开时，读取已保存版本，撤销栈属于运行中会话。

## 编辑操作

每一项放在 `batch.operations` 数组，或单独放在 `execute.operation`。两处接受同一套类型。

| `type` | 参数 | 能力与要点 |
| --- | --- | --- |
| `object_create` | `object` | 创建形状、文字、图片实例或群组；可设页面、父级、样式、可见和锁定状态。 |
| `object_update` | `object_id, patch` | 修改坐标、宽高、矩阵、几何、样式、可见性或裁剪；保持稳定 ID。 |
| `object_place` | `object_id, page_id` | 用实际源边界判定目标页或共享区，并处理相关的群组和沿路径文字／导向。 |
| `object_duplicate` | `object_id, new_id, descendant_ids?` | 复制整个子树，重映射内部文字导向，共享图像资源。可显式映射后代 ID。 |
| `object_delete` | `object_id` | 删除对象，群组同时删除后代；锁定后代会使事务失败。 |
| `object_reparent` | `object_id, parent_id` | 改父级，设为 `null` 解除。位置按局部矩阵解释；保持页面外观时应同步重算变换。 |
| `object_reorder` | `object_id, index` | 按文档对象数组下标改变叠放；同父级看相对顺序。 |
| `object_lock` | `object_id, locked` | 加锁或解锁自身；锁定祖先仍阻止编辑后代。 |
| `object_to_path` | `object_id` | 将矩形／圆角矩形／椭圆转为真实闭合路径，保留 ID、父级、位置和样式。 |
| `path_set` | `object_id, elements, fill_rule?` | 用明确的局部路径元素一次替换已有路径；省略规则保留原值。 |
| `path_node_update` | `object_id, index, element` | 替换指定规范化路径元素。 |
| `path_node_insert` | `object_id, index, element` | 在指定规范化索引前插入元素。 |
| `path_node_delete` | `object_id, index` | 删除指定元素，结果须仍是合法路径。 |
| `path_subpath_set_closed` | `object_id, subpath_index, closed` | 改一条子路径的开闭状态。 |
| `path_split_segment` | `object_id, index, t` | 在指定线段或曲线的参数 `0 < t < 1` 处划分，保持曲线轨迹。 |
| `path_boolean` | `left_id, right_id, result_id, operation, remove_inputs?` | 对同页闭合路径、矩形或椭圆的填充区域做 `union/intersection/difference/xor`。差集为左减右。输出根级路径；默认保留输入。 |
| `text_set_path` | `object_id, text_path` | 设置单行点文字的路径绑定；显式 `null` 解除绑定。 |
| `text_to_path` | `object_id` | 把实际排字转成路径，保留原 ID。文字有缺字、无法完整排下或无法生成单色轮廓时拒绝。 |
| `page_add` | `page` | 新增一张正尺寸页面，可与其他页面尺寸不同。 |
| `page_resize` | `page_id, width_mm, height_mm` | 改页面尺寸；对象尺寸和位置由各自操作控制。 |
| `page_delete` | `page_id` | 删除空白页，且至少保留一张页面。要删除含对象页时，可将明确授权删除的对象及页面操作放入同批。 |
| `resource_put` | `resource_id, resource` | 按 MIME、SHA-256 与 Base64 写入原始 PNG/JPEG；可先存资源再创建引用对象。 |
| `image_import` | `path, object` | 从本机文件直接导入图像并创建实例；相同原始字节可复用已有资源 ID。 |
| `resource_delete` | `resource_id` | 删除无引用资源；仍有对象使用时返回 `RESOURCE_IN_USE`。 |

路径和群组允许零几何框，实际可从路径或子树取边界。群组默认后代 ID 为 `new_id.1`、`new_id.2` 等。相同尺寸的多份阵列可用 `object_duplicate` 后用 `object_update` 设置各自位置。一份批次只能编辑一个文档；跨文档复制可从源模型和资源重建目标对象，记得把页面、父级、路径绑定和资源 ID 映射到目标。

## 对象、样式和坐标

### 数据形状

| 结构 | 字段与含义 |
| --- | --- |
| `Page` | `id, width_mm, height_mm`。页面原点在左上，X 向右，Y 向下。 |
| `Object` | 必填 `id, page_id, width_mm, height_mm, geometry`。可选 `parent_id, x_mm, y_mm, transform, style, visible, locked, clip`。位置默认 0，矩阵默认单位矩阵，默认可见、未锁。 |
| `ObjectPatch` | 可更新 `x_mm, y_mm, width_mm, height_mm, transform, style, geometry, visible, clip`。省略字段保留原值。传入的 `style` 或 `geometry` 为完整替换，改一个子字段时复制查询所得结构后修改；`clip: null` 明确清除裁剪。ID、所属页、父级与锁定状态使用相应操作处理。 |
| `rect` | `kind: "rect"` 与可选 `radius_mm`，默认为直角。 |
| `ellipse` | `kind: "ellipse"`，尺寸来自对象宽高；等宽高是圆。 |
| `path` | `kind: "path", d` 和可选 `fill_rule`；`d` 为 SVG 路径数据，规则 `nonzero`（默认）或 `evenodd`。 |
| `text` | `kind: "text", content, font_family, font_size_mm`，可带 `layout` 和 `text_path`。 |
| `image` | `kind: "image", resource_id`，可带 `fit: "contain"/"stretch"/"cover"` 和旧式局部矩形 `clip_mm`。默认 `contain`。 |
| `group` | `kind: "group"`；子对象通过 `parent_id` 连接。群组裁剪、矩阵和整体透明度作用于子树；组自身的填充和描边不绘制。 |

**变换。** 六参数矩阵为 `[a,b,c,d,e,f]`，对应 `(x,y) → (a*x+c*y+e, b*x+d*y+f)`。从对象局部到页面按 `父级世界矩阵 × transform × translate(x_mm,y_mm)` 组合。镜像、非等比缩放、剪切和绕指定点旋转都可用矩阵表达。需要保持既有外观时，先取得原有世界变换和父级。使用绝对位置或变换时避免重复叠加平移。

**边界和共享区。** `bounds_mm` 按 `[x,y,width,height]` 表示页面上的源几何或文字墨迹边界，描边与通用裁剪另处理。椭圆采用实际极值。对齐时可先查各对象边界，再将算出的变换放到一次 `batch`。`_workspace` 是跨页共享工作区的对象归属，不是 `Page`。同批完成几何编辑并调用 `object_place`，源框只要接触目标纸张就归该页，完全在纸外则归共享区。SVG、PNG、PDF 只输出页内对象并按纸张裁切；整份 CDR 可包含共享层。

**通用裁剪。** 对象的 `clip` 使用 `{"kind":"rect","rect_mm":[x,y,width,height]}` 或 `{"kind":"path","d":"M 0 0 H 10 V 5 Z","fill_rule":"nonzero"}`。坐标属对象局部，宽高可为 0。自身、祖先、图片旧式裁剪及 `cover` 可视框相交。`object_get.active_clips` 给出每项的所属对象、来源及 `world_transform`。裁剪会影响几何拾取，查询框仍可用来核对源尺寸。

**样式。** `Style` 必填 `fill, stroke, stroke_width_mm, opacity`。填充和描边可用 `none`、`#RRGGBB`、`#RRGGBBAA`、连续透明度 `rgba(30,90,180,0.5)`、`cmyk(C,M,Y,K)`（各通道整数 0～100）或 `cmyk255(C,M,Y,K)`（0～255）。CMYK 源值可保留，屏幕和 SVG／PNG／PDF 用无 ICC 管理的 RGB 近似。`opacity` 为 0～1，群组透明度按整体合成。可选 `stroke_linecap` 为 `butt/round/square`，`stroke_linejoin` 为 `miter/round/bevel`，`stroke_miterlimit` 默认 4、最小 1。可选 `stroke_scale_with_object` 默认 true；设为 false 时，支持的矢量描边按页面毫米保持宽度。固定描边可带 `stroke_fixed_nib`，其中 `stretch_percent` 为 1～99 的整数，`angle_millionth_degrees` 为有符号 32 位整数，0 表示竖向，90,000,000 表示横向。固定椭圆笔尖需要页面固定模式和受支持的矢量对象；活动的页面固定描边还要求世界矩阵可逆。

### 路径

`PathElement.type` 有 `move_to{to}`、`line_to{to}`、`quad_to{control,to}`、`cubic_to{control1,control2,to}` 和 `close`；每个坐标是一对局部毫米数。节点索引从 0 开始，包含起点和闭合元素。先 `path_get`，再使用实际返回的 `elements` 和 `subpaths` 索引。编辑后重新读取索引。路径布尔按填充区计算，描边不参与；有自身／祖先裁剪的输入须先在适当的工作版本解除裁剪。矩形圆角和椭圆转曲后成为可独立编辑的节点。

### 文字

`layout` 支持 `mode: "point"/"area"`、`align: "left"/"center"/"right"`、`letter_spacing_mm` 和 `line_height_mm`。字号用 `font_size_mm`；点值换算为 `pt × 25.4 / 72` 毫米。点文字支持显式换行；区域文字以对象宽度自动换行并按对象高度检查溢出。默认行距为字号的 1.2 倍。中英文使用系统实际字体；`text_measure` 给出实际字体、UTF-8 文本行范围、字形原点和轮廓变换、`overflow`、`outline_supported` 等。

`text_path` 包含 `path_id` 与可选 `start_offset_mm, baseline_offset_mm, anchor`，锚点为 `start/middle/end`。导向为同页、单一连续且有长度的路径，可开放或闭合。绑定适用于单行点文字，段落对齐用 `left`，路径对齐用 `anchor`。`text_set_path` 可显式解除绑定。需要删仍被引用的导向时，先解除相关文字绑定，或按任务要求先转曲。

### 图片

`Resource` 为 `mime, sha256, data_base64`，支持 PNG 和 JPEG。保存的资源保留原始编码字节与可查询的 ICC、EXIF 等元数据记录，渲染采用该版本实际支持的色彩及位深。无 EXIF 自动旋转。单张原图上限为编码 64 MiB 和解码 6400 万像素。IPC 请求还有 16 MiB 上限，大图可用本地 `image_import` 传路径。相同字节的多个实例使用同一资源，实际 `resource_id` 以读回对象为准。`contain` 居中保持比例，`stretch` 拉伸，`cover` 保持比例铺满并在框处裁剪。

## 文件、输出和桌面交互

| 功能 | 实际规则 |
| --- | --- |
| 原生 `.arranger` | `save` 写完整源模型。读取 v1～v5；普通页内 RGB 为 v1，含共享区为 v2，CMYK 为 v3，页面固定描边为 v4，固定椭圆笔尖为 v5。实际写出取所需的最高版本。 |
| 按页 SVG | `export format=svg`。保留矢量、裁剪及支持的图片和文字表达；默认点文字可为 SVG 文本，沿路径及显式排版的轮廓输出见 [细节](https://github.com/loaye1203/Arranger/blob/main/docs/API.md)。 |
| 按页 PNG | `export format=png`。`dpi` 默认 96，允许 1～2400，输出白底，最大 6400 万像素。 |
| 单页或多页 PDF | 单页 `export format=pdf`；多页 `pdf_export`。省略页数组输出全部，显式传唯一 ID 列表可重排。最大 5080 mm／边；彩色字形可能使该页以指定 DPI 栅格化并返回 `PDF_RASTERIZED`。 |
| CDR 14.0／21.0 保编辑 | `cdr_preflight` 和 `cdr_export` 都用 `mode: "editable"`。受支持的文字及对象结构继续可编辑。可指定 `page_id`，省略则导出整份。 |
| CDR 14.0／21.0 保外观 | 两个命令用 `mode: "appearance"`。只在导出副本转换受支持的文字为轮廓。原稿若明确要求主动转曲，先在编辑事务用 `text_to_path`。 |
| CDR 格式能力 | `format` 省略默认为 `cdr14`。省略 `mode` 的旧调用为实验交换，并且不能带非空 `page_id`。早期 `save_check.can_save` 判断严格完整保真，实际交付用 `cdr_preflight.can_export`。CDR14 的群组整体透明等组合可能要求 21；按返回结果说明版本选择。 |
| 文件冲突与恢复 | 读写使用绝对路径。导出默认 `overwrite: false`。原生同路径保存由会话绑定及磁盘冲突保护；另存使用新的目标路径。可通过恢复命令读取已校验的备份进入新会话。 |
| 桌面与系统状态 | 选择、视图缩放和平移、工具状态、系统剪贴板、文件对话框、打印对话框属于桌面。Agent 可用对象 ID、明确坐标、PDF 输出及本机系统已有能力完成对应任务。正式 API 没有通用点击菜单或控制系统打印机的命令。 |

桌面还有节点吸附、尖角／平滑／对称控制、跨文档剪贴板和对齐分布等交互。对应文档结果可以由矩阵、路径节点、对象／资源重建或多项编辑组成。桌面输入及截图测试钩子只在测试构建中启用，常规请求范围以本手册为准。

## 可直接运行的后台能力示例

将下面的 JSONL 传给 `arranger run -`。它在内存创建一个文档，演示从后台设置页面固定椭圆描边和局部裁剪，并查询两项设置。换成现有文档时，用它实际的会话和 revision。

```jsonl
{"protocol_version":1,"request_id":"new","command":{"type":"document_new","document_id":"demo","width_mm":210,"height_mm":297,"unit":"mm"}}
{"protocol_version":1,"request_id":"draw","command":{"type":"batch","document_id":"demo","expected_revision":0,"unit":"mm","operations":[{"type":"object_create","object":{"id":"sample","page_id":"page-1","x_mm":10,"y_mm":15,"width_mm":24,"height_mm":12,"geometry":{"kind":"rect","radius_mm":2},"style":{"fill":"rgba(30,90,180,0.5)","stroke":"#000000","stroke_width_mm":0.4,"opacity":1,"stroke_scale_with_object":false,"stroke_fixed_nib":{"stretch_percent":50,"angle_millionth_degrees":90000000}},"clip":{"kind":"rect","rect_mm":[0,0,16,10]}}}]}}
{"protocol_version":1,"request_id":"read","command":{"type":"object_get","document_id":"demo","object_id":"sample"}}
```

查询返回源边界 `[10,15,24,12]`、Style 中的固定椭圆笔尖，以及 `active_clips` 中的局部矩形。若需解除裁剪，用同一事务接口发送 `{"type":"object_update","object_id":"sample","patch":{"clip":null}}`。

CDR 模式用下列两条独立命令，按前面介绍的信封封装。首条可用时再发第二条，把保存位置换成实际绝对路径。需要整份输出时省略 `page_id`。

```json
{"type":"cdr_preflight","document_id":"main","format":"cdr14","mode":"editable","page_id":"page-1"}
```

```json
{"type":"cdr_export","document_id":"main","format":"cdr14","mode":"editable","page_id":"page-1","path":"G:/output/design.cdr","overwrite":false}
```

## 独立扩展与能力来源

照片临摹和自动重画由独立的离线 OCR 工作台提供，下载和依赖说明见 [0.1.0 离线 OCR 扩展版](https://github.com/loaye1203/Arranger/releases/tag/v0.1.0)。它有独立的入口和模型，使用自带的编辑器。

装在本机的可执行版本实际决定支持范围。Windows 0.1.0 的 `describe` 在 `cdr_capabilities` 中列出 CDR 预检和显式交付，却在它当时内嵌的 Schema 中缺少 `cdr_preflight`、`cdr_export.mode` 和 `cdr_export.page_id`，样式规则也漏了连续 `rgba(R,G,B,A)`。这些能力已在本机运行确认，仓库 [机器 Schema](api-v1.schema.json) 已补齐；依据老版本自动生成工具时，用本文或新版 Schema 补齐这些字段。

核对来源：[命令与操作定义](https://github.com/loaye1203/Arranger/blob/main/crates/arranger-core/src/command.rs) · [对象模型](https://github.com/loaye1203/Arranger/blob/main/crates/arranger-core/src/model.rs) · [CLI 入口](https://github.com/loaye1203/Arranger/blob/main/crates/arranger/src/main.rs) · [接口详细行为](https://github.com/loaye1203/Arranger/blob/main/docs/API.md) · [CDR 支持范围](https://github.com/loaye1203/Arranger/blob/main/docs/API.md)。

## 0.1.2 批量编辑与撤销

每份文档最多保留最近 100 步撤销记录。一次成功的批量编辑只占一步。
`batch` 逐项检查改动对象，在提交前对全文档做完整校验。如果最后一步校验失败，整批回滚。此时 `rolled_back` 为 true，错误中没有 `failed_operation`。请检查对象之间的依赖关系。分步事务 `begin` 和 `execute` 仍在每步执行完整校验。
Windows 安装版的快捷方式和文件关联使用 `arranger-desktop.exe`。调用命令行接口请使用同目录的 `arranger.exe`。


## 二维打标导出

桌面“导出”菜单提供 PLT（激光）和 WMF（气动）。默认输出当前页，可勾选“仅导出选中对象”。接口示例按实际路径和对象 ID 调整。

```json
{"protocol_version":1,"command":{"type":"export","document_id":"main","page_id":"page-1","format":"plt","path":"/absolute/plate.plt"}}
{"protocol_version":1,"command":{"type":"export","document_id":"main","page_id":"page-1","object_ids":["plate","label"],"format":"wmf","path":"/absolute/plate.wmf"}}
```

仅这两种格式支持 `object_ids`，指定时须为当页非空、无重复的对象 ID 列表。选择群组包含其后代，父子同时选中只绘制一次。跳过隐藏、完全透明、共享区及其他页对象。轮廓按页面变换后的毫米坐标以 0.01 mm 容差折线化，文字使用本机字形轮廓，注意返回的字体替换告警。不会改写文档。不同对象之间的重叠线条不会自动去重。

- PLT 使用 HP-GL 单笔绝对坐标，左下角为页面原点，Y 向上，每毫米 40 单位。仅输出轮廓或中心线，无填充扫线、颜色、速度和功率指令。
- WMF 使用带定位头的 3.0 格式，以图形外框定位，Y 向下。每英寸 2540 / 1270 / 1016 / 508 / 254 单位，按跨度选择可容纳的最高精度。白色和黑色填充均保留，先填充，再绘制独立轮廓。页面上的圆笔宽度小于 1 磅时按逻辑坐标量化，闭合路径用多边形，开放路径用折线。达到 1 磅（25.4/72 mm）或笔宽随方向变化时，按轮廓区域输出填充图形。设备可能分别执行填充与描边，生产前请核对实际走针路径。
- 不支持图片、裁剪、半透明、缺字、无法转曲或路径溢出的文字。无可见轮廓、坐标超限或路径因量化无法维持开闭状态时拒绝写入。先核对目标软件导入的尺寸、方向、开口和内孔。生产设备互通需另行验证。
