# 技术参考与开发说明

本文保留原 README 的详细说明，供开发和排查问题时参考，其中目录结构为模块拆分前的记录。当前模块职责见 [module_structure.md](module_structure.md)，日常使用请阅读项目根目录的 [README](../README.md)。文中的代码与资源路径均相对于项目根目录。

使用 macroquad 渲染 Spine 角色的 Rust 照相亭，支持多角色独立换装、装备/宠物、分轨动作、多场景、透明拍照及独立 Project 创作。

角色资源来自同目录下的 Unity 参考工程 `../KanadeSA`（只读），默认展示参数与参考工程保持一致：

- Spine 运行时：[`rusty_spine`](https://crates.io/crates/rusty_spine) 0.8（由官方 Spine C Runtime 转译，支持 **Spine 4.2**；当前资源为 `4.2.43`）
- 默认角色/皮肤：`Fox/-Fox`（Unity 预制体 `Character Local` 中的 `initialSkinName`）
- 默认动画：`idle/idle`，九种多轨动作预制内嵌于 `src/model.rs`，运行时不读取 `_animation.json`
- 共享 AnimationStateData 的默认混合时间为 `0.2s`；逐轨重配、initial→loop 和交替射击使用零混合，确保暂停、seek 与保存恢复保持确定性
- 照相亭默认 16:9，支持 16:10、4:3、3:2、1:1、4:5、3:4、9:16；表情使用八扇区轮盘。参考 Unity 相机 `orthographic size = 5`，宽于设计比例时匹配宽度，不拉伸场景。骨骼导入缩放 `0.01`、`basePlayerScale = 0.9`，角色默认位置为 `(0, -3)`；Preview 沿用窗口高度 42% 的初始比例和底部留白，仅在附件、宠物或 GEM 超出预览区时缩小，缩放以脚部为锚点缓动。脚下 spring 平台不参与取景边界计算

## 运行

```bash
source ~/.cargo/env   # 如果还没把 cargo 加入 PATH
cargo run
```

首次运行需要从 crates.io 下载并编译依赖。`Cargo.toml` 中为调试构建的依赖开启了优化（`opt-level = 2`，`rusty_spine` 为 3）：否则解析 12 MB 骨骼文件、解码 4096×4096 PNG 会非常慢。

狐狸加载动画结束后显示动态项目大厅。上次打开的 ID 只决定选中项。更衣室使用独立预览会话，按 Esc 返回。

每次打开 Preview 都从 Idle 开始，不继承照相亭的动作、暂停状态或轨道进度；角色及宠物的镜像、位置、缩放、旋转、瞄准角度和颜色使用独立默认值。Preview 内主动切换动作或试用装备不影响照相亭动作和场景属性。
更衣室左侧为分类与物品网格，右侧使用独立角色和宠物控制器。画面只显示当前页面，底层照相亭暂停。

物品网格沿用 Unity `SkinGenerator.GetEnableSparkle`：五类服饰、伞和武器按 `useCosmeticsAnimTrack` 显示左上角高级物品烟花标记，角色、宠物与 Emote 不显示；标记使用 Unity 原图并适配明暗主题。
实际穿戴带该标记的饰品或显示动态武器时，会自动叠加原版 `misc/cosmetics` 动画，恢复催眠眼镜旋转、帽子/项链变形等效果。该层遵循角色暂停，独立保存进度，录制 GIF 时同步从零推进；不改变九种动作预设或其控制轨道。原版资产证据与实现边界见 `docs/cosmetics-animation.md`。

## 照相亭

- 人物列表可添加角色，复制当前外观并分配新 ID。点击画布或列表切换当前角色，拖动角色或宠物改变位置。高级面板支持移除人物。
- 右下角提供项目、保存和设置。左上角切换背景、人物、拍摄或隐藏界面。

- 「高级」用左右位置、前后远近和离地高度表示角色位置。远近数值越大越远，离地高度 0 表示落地。这里也能调整大小、旋转、相对角度、影子透明度、颜色与等级。调整远近保持离地高度，调整离地高度不改变深度。
- 角色使用场景世界坐标。宠物可使用角色参考系（相对角色容器的位移，乘角色所处深度的透视系数）或世界参考系（绝对坐标）；切换参考系时保留当前世界位置，宠物大小按自己的世界 Y 计算。
- 「动作」提供九种固定预设，支持暂停、播放及进度、速度和循环控制。每个预设有固定的 controlTrack（Emote 为 1，其余为 0，均为零基索引）。预设及 controlTrack 内嵌在 Rust 代码中。预设轨道随实际装备解析，换装保留不受影响轨道的进度。
- 人物面板打开实际装备与表情选择器。表情可以直接使用更衣室配置项，或在轮盘中按原目录顺序选择。选择后启用 Emote 动作。
- 背景列表使用配置中的 `thumb` 和 `color`。滚轮、拖动和翻页切换可见行。拍摄页管理 PNG、GIF 和两种 PSD 输出，以及水印、比例和透明开关。
- F12 拍照，保存到当前项目的 `photos/`。文件名使用本地时间 `yyyyMMddHHmmss.png`，同秒追加标识。默认最长边 1920，可选 1280 或 2560。

### GIF 录制

系统需安装 `ffmpeg` 并放到 PATH；拍照不依赖 ffmpeg。点击拍摄页的「录制动图」，默认 720 像素最长边、20 fps、均衡质量；大小可选 480 / 720 / 1080，帧率可选 10 / 20 / 25 / 50，质量可选小文件 / 均衡 / 最佳（64 / 128 / 256 色，后两档带抖动）。这些帧率可由 GIF 的 1/100 秒时间精度准确表达。

录制时长为**当前选中角色控制轨道的当前片段长度 ÷ 播放速度**，暂停不影响录制，零速/空轨道不可录制；从该片段第 0 秒开始，所有角色同步按固定步长推进。不把 initial+loop 拼成更长的片段；最后一帧补齐到所选帧率，误差小于一帧。录制场景是独立控制器副本，编辑、预览、暂停、卡顿均不会改变已开始的录制或丢帧。

绿布的「透明背景」开关同样用于 GIF。直接使用离屏 alpha，保留角色本身的绿色。GIF 只有一级透明（alpha 阈值 128），不能保留 PNG 的半透明阴影和边缘，可关闭阴影获得更干净的贴纸效果。导出不含 GUI，文件在当前项目的 `gifs/`。

采集进度与编码状态显示在拍摄页，支持取消。PNG 帧写入和 FFmpeg 编码在后台，队列有界，临时文件只在当前项目 `gifs/.recording-*` 任务私有目录内，完成、失败或取消后清理。使用两遍编码避免缓存整段原始帧。单次最长 120 秒、原始帧数据不超过 2 GB，超限会提示降低大小或帧率，每遍编码有 5 分钟超时。录制与编码期间禁止切换或新建项目。阴影、宠物、宝石及输出质量属于编辑器设置，独立自动保存。

### Project 项目

大厅支持新建、导入、搜索和打开。新项目默认为 16:9 绿布，打开和导入按存档恢复。项目菜单支持保存、重命名、导出和返回大厅。项目名支持中文及重复名称，最长 80 个字符。目录使用稳定 ID，重命名不会移动目录。

项目列表、打开和导入的读取阶段可按 Esc 取消，60 秒超时后丢弃结果。若系统读取仍未返回，读取线程会占用该槽位，防止重复请求堆积。写盘期间延迟处理退出请求，30 秒后显示耗时提示。

返回大厅或关闭编辑窗口时可选择保存、放弃修改或取消。保存失败时保留当前项目。放弃修改保留已经导出的作品。

每个项目位于 `projects/<id>/`，角色、场景及导出文件相互隔离：

```text
projects/<id>/
├── project.json       # 显示名称、画布比例、保存时间、角色数量
├── characters.json    # 独立角色配置
├── scene.json         # 独立场景配置
├── thumbnail.png      # 最近保存的概览，最长边 480 像素
├── photos/            # PNG 照片
├── gifs/              # GIF 与录制临时目录
└── psd/               # 分层 PSD 及可选的图册和索引，首次导出时创建
```

每次保存都会根据当前画布比例重绘低分辨率概览，包括角色和场景，不含 GUI；绿布即使开启透明导出，概览仍保留背景。项目浏览器按最近保存时间排序，缩略图保留完整比例。

「导出项目文件」 将当前工程保存为单个 `.kanade-project.json` 文件，包含项目名称、舞台比例、完整角色配置和场景配置。系统输入框默认给出 `exports/<项目ID>-<时间>.kanade-project.json`，可改为其他文件路径；缺少工程后缀时自动补全，已有文件一律拒绝覆盖。工程不包含照片、GIF、缩略图或安装资源，也不包含编辑器全局偏好；导出成品仍留在各项目目录。

「导入项目」 输入工程文件路径，按 1.0 格式校验角色引用、场景与舞台比例，并完整构建运行实体后导入为新 ID 的独立项目，保留名称和创作内容，按导入比例重新生成概览。重复导入同一文件也不会覆盖已有项目；无效 JSON、比例、资源或动作以及保存失败均不会替换当前现场。只接受 1.0 工程文件，不再提供旧场景目录导入或自动迁移；原 `saves/` 文件和原照片/GIF 不移动、不删除。

项目中的两份创作 JSON 分别保存：

- `characters.json`：稳定角色 ID、动物/服饰 inventory ID、装备、每种枪的皮肤名、`equipment.loadout` 搭配配置（近战和表情）、实际 `weapon` / `emote`、等级、各轨道当前片段/时间/速度/循环、暂停状态、宠物动画时间与装饰层 `animation.cosmetics_time`。旧存档缺少 loadout 时从原选择补全，保留实际武器、表情和动画状态。
- `scene.json`：背景、水印、透明开关、选中角色及通过 `character_id` 引用的场景变换，不嵌入完整角色数据。

两份 JSON 具有相同 revision；保存先写入并同步 `.pending`，再替换当前文件，保留完整 `.previous` 配对供中断后恢复。加载先校验并完整构建新实体，再替换现场；无效资源或动作不会清空当前场景。空场景也可以保存恢复。不要将不同次保存的两份 JSON 混用。

根目录 `editor_settings.json` 保存语言、垂直同步、主题、面板页签、输出参数、显示开关和上次打开的项目 ID。旧 `inspector_tab` 的 0、1、2 分别对应高级、动作和拍摄，3 和 4 分别对应背景和宠物。旧 `inspector_visible` 保留用于文件兼容，隐藏界面仅对本次查看生效。旧 `saves/preferences.json` 的主题和垂直同步设置在根目录配置首次创建时迁移，旧文件保留。

设置变化后由后台先同步 `.pending` 再替换，成功后才标记已保存。失败时等待 15 秒重试，退出前对未保存的设置再尝试一次。画布比例随项目保存，角色、装备、动作、变换、背景、水印和透明开关由项目内 JSON 管理。

## 换装

搜索框点击后通过与 phira 相同的 `inputbox` 异步接口打开系统输入对话框，
由系统处理中文输入法、组合输入和粘贴；确认后更新搜索，取消保留原内容。
Linux 需要 `zenity` 或 `yad`（Fedora：`sudo dnf install zenity`）。
搜索名称只匹配当前语言翻译，不使用英文回退；inventory ID 仍可跨语言查找。
移动端后端尚未实机验证：Android 打包还需接入 `inputbox-android` AAR 并初始化 JNI 后端，
不能仅启用 Rust 依赖就视为完成 Android 输入支持。

UI 点击音效使用 phira 的 `button.ogg`，位于 `assets/audio/ui/button.ogg`，启动时加载一次。
按钮、分类、搜索框、物品选择和语言选择播放点击反馈；悬停、滚轮及拖动滚动不播放。
Linux 构建需安装 ALSA 开发库（Fedora：`sudo dnf install alsa-lib-devel`；
Debian/Ubuntu：`sudo apt install libasound2-dev`）。缺失时链接器会报告找不到 `-lasound`。

保存和导出结果显示在顶部，详细错误记入日志。设置面板分通用、显示、照相亭和输出页。角色和物品名支持配置中的 12 种语言，日语搜索进行 NFKC 规范化与假名转换。界面使用 Rubik 和 Source Han Sans。主题只影响界面。垂直同步在重启后生效。

应用内弹窗打开时清空底层命中区，Tab 和 Shift+Tab 循环移动焦点，Esc 或点击遮罩关闭。淡出期间保留绘制命令并拦截输入。系统输入框由操作系统管理。

更衣室支持分类、搜索、多词筛选和清空装扮。「搭配详情」列出皮肤、预览动作和五类服饰。左侧分类列表和图标网格只提交可见单元格。动物和服饰按稀有度排序，空服饰固定在首位。

装备采用平级分类：`Weapon-Melee`、`Weapon-AK47`、`Weapon-UZI` 等，不提供投掷物分类入口；
每种枪单独分类，分类内选择皮肤，不再合成枪械 None。`Umbrella`、`Pet` 和 `Emote` 独立选择。
装备列表保留原始顺序和原有空项，默认选择第一项（伞为红伞，宠物第一项为配置原有的空宠物）。新角色的实际近战和表情也默认第一项，旧存档保留已保存的实际选择。
Preview 使用共享资源但独立控制器的试穿实体；武器/表情选择只编辑搭配并在 Preview 试用，不改变照相亭当前武器、表情或动作进度。所有枪皮分别保留选择，切换到另一把枪不会丢失配置；Emotes 按 `_emotes.json` 顺序显示，第一项为默认舞蹈，不插入 None。返回后通过照相亭图标选择实际使用内容。
图标路径为 `assets/icons/{配置 icon 转小写}.png`；枪械按 `weapon.icon + skinNames[index]` 拼接。缺省、假路径或加载失败统一采用 Unity 的 `UI/InventoryIcons/item_rejection_letter`，不会以 None 圆叉代替无图标物品。
特殊伞通过独立 atlas 重映射模板，GEM 随等级变化；宠物继承角色颜色，不提供点击触摸动作彩蛋。

图标位于 `assets/icons/ui/inventoryicons/`，仅包含从 Unity Resources 按配置路径复制的 PNG，
文件路径统一小写。后台解码队列容量为 64，结果队列容量为 8，每帧最多上传 8 张。缓存超过 192 项时释放当前帧未使用且已处理的资源。

GUI 按 1280×720 逻辑尺寸连续缩放。窗口默认和最小尺寸为 1280×720，窗口管理器缩小窗口后由事件循环请求恢复横屏尺寸。布局、鼠标和触摸共享坐标系。画布保持项目比例，屏幕像素与逻辑坐标通过 DPI 转换。

来源与许可证见 `THIRD_PARTY_NOTICES.md`。

从项目根目录的 `assets/configs/` 读取 JSON 配置。角色列表以 `_characters.json` 为准，
保留配置顺序，并使用 `spineSkin`、`spineBaseSkin`、`needsCutHats` 和
`customShiaHeadband` 规则。界面名称读取 `_languages.json` 中的当前语言，缺失显示名可回退英文，搜索不回退。

- `C` 循环选择面饰/颈饰、衣服、眼镜、帽子、胡子五个类别。
- `Q` / `E`：切换所选类别的上一件/下一件物品；`None` 表示卸下该类别。
- `Backspace`：卸下所有装扮。
- GUI 角色列表：更换角色，保留当前装备并按新角色的基础皮肤重建。

五个类别分别对应 `_neck.json`、`_clothes.json`、`_glasses.json`、
`_hats.json`、`_beards.json`。换装遵循 Unity `SARCharacterController`：
共享原始角色附件，自定义皮肤中仅复制服装模板并替换 atlas region，
支持 `#BASE_ANIMAL`、`includeFront`、`regionCut`、特殊头巾和头发隐藏。
换装不重启当前动画；卸下装备会重建皮肤并清理旧插槽附件。
缺失模板、插槽或贴图区域时保留原装扮并记录英文警告。
装备另从 `_weapons.json`、`_umbrellas.json`、`_pets.json`、`_emotes.json` 读取。

## 目录结构

```
.
├── Cargo.toml
├── src
│   ├── main.rs            # 窗口、资源初始化与验证入口
│   ├── assets.rs          # 应用资源路径、内嵌配置与 JSON 加载入口
│   ├── character.rs       # 共享资源、独立角色/宠物控制器与 Preview 构图
│   ├── animation.rs       # 多轨动作解析、initial/alternate、seek 与恢复
│   ├── equipment.rs       # 平级装备类别、稳定皮肤名与附件配置
│   ├── booth.rs           # 场景层、坐标/透视、排序、影子/水印与拍照
│   ├── model.rs           # 角色数据、场景引用与内嵌动作预制
│   ├── persistence.rs     # 双 JSON 配对、暂存与恢复
│   ├── project.rs         # 项目元数据、安全 ID、项目列表与 1.0 工程文件
│   ├── preferences.rs     # 编辑器设置独立自动保存
│   ├── verification.rs    # 可选真实 GPU 验证入口
│   ├── sprite_material.rs # 离屏 RGBA sprite 混合
│   ├── wardrobe.rs        # 配置目录、服装模板重映射、自定义皮肤与可见性
│   ├── gui/               # GUI 展示层
│   │   ├── mod.rs         # GUI 模块入口
│   │   ├── app.rs         # 事件循环与会话管理
│   │   ├── layout.rs      # 逻辑坐标和画布取景
│   │   ├── frame.rs       # 绘制列表和命中区
│   │   ├── render.rs      # 主线程绘制
│   │   ├── studio.rs      # 照相亭
│   │   ├── style.rs       # 更衣室
│   │   └── update.rs      # 事件处理与副作用
│   ├── logging.rs         # 控制台日志和按天轮转的日志文件
│   └── spine_renderer.rs  # rusty_spine -> miniquad 渲染器（着色器/混合模式/纹理）
├── assets/                # 随应用分发的资源，与用户创作数据分离
│   ├── audio/             # UI 音效
│   ├── booth/             # 场景/GEM/影子/水印及各目录 sprites.json
│   ├── configs/           # 角色、服饰、装备、宠物、场景与多语言 JSON
│   ├── fonts/             # 字体与字体许可证
│   ├── icons/             # UI/Inventory 图标
│   └── spine/
│       ├── pets/          # 宠物骨骼和 atlas
│       ├── spring_platform/ # Preview 平台
│       ├── umbrellas/     # 独立伞 PNG 和生成的 atlas
│       └── characters/character_01/
│           ├── skeleton.atlas
│           ├── skeleton.skel.bytes
│           └── skeleton*.png
├── tools/
│   ├── import_unity_booth.py # 只读参考工程的资源导入脚本
│   ├── compact_json.py    # 保留字符串和数值文本的 JSON 紧凑化
│   └── verify_recorder_outputs.py
├── tests/                 # Spine 回归测试
├── vendor/                # 本地依赖及修补说明
├── projects/              # 用户工程与项目内照片/GIF（不入 Git）
├── exports/               # 默认工程文件导出目录（不入 Git）
└── editor_settings.json   # 编辑器全局偏好（不入 Git）
```

## 资源整理约定

`assets/spine/characters/<角色目录>/` 下每个角色保持一套统一命名：

- `skeleton.atlas`：Spine 导出的 atlas 文件
- `skeleton.skel.bytes`：Spine 二进制骨骼
- `skeleton.png`、`skeleton_2.png`、...：atlas 中引用的分页贴图

atlas 文件中的贴图名必须与实际文件名一致（本项目的 `skeleton.atlas` 已从原始 `Character_full*.png` 重命名并同步更新）。

从项目根目录运行应用；安装资源统一由 `src/assets.rs` 管理。场景配置和工程仍保留
`Booth/...`、`UI/...` 等原始逻辑标识，只在文件读取时加上 `assets/` 路径，
因此既有项目不需要修改。Spine atlas 和分页图片保持相邻，`sprites.json` 保持与图片同目录。

资源 JSON 统一去除缩进和字符串外空白，保留键顺序、原始字符串、数值文本及全部字段；
工程、角色/场景存档、备份和编辑器偏好的后续保存也使用紧凑 JSON，不改变数据格式。
已有用户工程、导出和编辑器设置不会被本次整理改写。重新导入资源时脚本直接生成紧凑 JSON；
手工更新后可运行 `python3 tools/compact_json.py`，默认仅处理 `assets/`，不扫描用户数据或 vendor。

## 添加新角色

1. 在 `assets/spine/characters/` 下新建目录，例如 `character_02`，放入整理好的 `skeleton.atlas`、`skeleton.skel.bytes` 和贴图。
2. 在 `src/character.rs` 的 `CHARACTERS` 数组中追加一项 `CharacterConfig`：
   - `atlas_path` / `skeleton_path`：资源路径
   - `skin`：要使用的 Skin。注意本资源的 `default` Skin 只有一个占位附件，必须指定完整 Skin（如 `Fox/-Fox`）
   - `animation`：起始动画，不存在时会自动回退到 `idle/idle` 或第一个可用动画
   - `backface_culling`：是否启用背面剔除；现有资源默认关闭
3. `cargo run` 即可。

若新骨骼使用不同的角色/服饰目录，需要同步提供 `assets/configs/` 中相应配置。
运行时只展示 `spineSkin` 和 `spineBaseSkin` 都存在于该骨骼中的角色。

## 实现说明

### 日志

运行时使用 `tracing`，控制台输出本地时间戳、级别、模块和消息，交互式终端启用颜色。
平均 FPS 和平均帧耗时每秒记录一次，所有运行时日志消息均使用英文。
日志同时由后台线程写入 `logs/kanade_sa.YYYY-MM-DD.log`（按 UTC 日期轮转），
保留最近 7 份；`logs/` 已加入 Git 忽略。正常退出会刷新文件队列，panic 会记录到日志。

默认日志级别为 `info`，可通过环境变量调整：

```bash
RUST_LOG=debug cargo run
RUST_LOG=info,kanade_sa::performance=warn cargo run # 隐藏每秒性能日志
```

通过 `[patch.crates-io]` 使用 `vendor/rusty_spine` 中的 0.8.0 本地修正版。
原版 `NoScale / NoScaleOrReflection` 骨骼变换缺少父级方向向量归一化，
会使不继承缩放的骨骼仍随父级缩小（如 `menu/lab_embryo` 的头部）。
修复与 Unity 参考 Spine 插件 `Bone.UpdateWorldTransform` 对齐；详见
`vendor/rusty_spine/PATCHES.md`。本地版同时修复 `Color::clamp()` 对绿、蓝、alpha 的错误赋值。
请保留 vendor 目录，`cargo test` 包含继承与颜色回归测试。

macroquad 自带的 `Material`/`draw_mesh` 只支持 `position + uv + color` 顶点和固定混合模式，而 Spine 需要额外的 `dark_color` 顶点属性以及 Normal/Additive/Multiply/Screen 四种混合模式。因此 `spine_renderer.rs` 通过 `macroquad::window::get_internal_gl()` 直接提交 miniquad 绘制调用，同时继续用 macroquad 的 `Texture2D` 管理纹理生命周期。

贴图采用**首次使用时才加载**的策略：当前角色的 atlas 包含 10 张 4096×4096 贴图，按需加载可避免一次性占用数百 MB 显存。

不可变 skeleton/atlas、配置及语言目录通过 `Arc` 共享。原始角色 mesh 保留共享身份以维持 deform；
region 模板单独复制，外部伞 mesh 使用 linked clone。实体 controller 必须先于其 custom skin 释放。

## 资源导入与验证

已有资源可直接运行，无需 Unity。需要重新同步只读参考资源时，在本工程运行：

```bash
python3 tools/import_unity_booth.py ../KanadeSA
cargo fmt --all -- --check
cargo clippy --locked --offline -- -D warnings
cargo test --locked --offline --quiet
cargo run --quiet -- --verify-psd target/psd-verify
cargo run --quiet -- --verify-booth target/booth-verify
cargo run --quiet -- --verify-recorder target/recorder-verify
python3 tools/verify_recorder_outputs.py target/recorder-verify # 需 Pillow、ffprobe
```

导入脚本仅向本工程 `assets/` 复制图片/配置并生成紧凑 JSON 元数据，不写入参考工程。`assets/booth/xxx/sprites.json` 保存原图尺寸、PPU、
pivot、过滤、mipmap、色彩空间及其他导入设置；渲染按 PPU/pivot 转换坐标。
Unity 世界 Y 向上、相机半高 5；Booth 配置单位换算为 `5 / 67.5`，物体深度为 `(offsetY + zOffset) × 5 / 67.5`。

GPU 验证需图形会话，使用实际渲染和保存路径，输出各场景照片、透明 PNG、保存恢复前后图像、
多种窗口尺寸下的照相亭与伞/GEM Preview。无图形环境可运行 `cargo test`，包括真实骨骼动作、
全角色/服饰、武器皮肤和伞遍历，以及独立实体、JSON 引用与恢复校验；完整遍历可能需要数分钟。
Recorder 验证使用真实 GPU/ffmpeg，覆盖四档帧率、三档色数、透明/不透明、正方形画布、速度与时长、照片 alpha、取消、重复启动保护、零速拒绝、编辑场景隔离、渲染开关和主题不污染导出；Python 脚本逐帧检查输出的时长、帧数、透明度与动画变化。
