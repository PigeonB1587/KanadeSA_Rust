# 核心模块职责

模块入口保留数据类型、状态和主要调度逻辑，子模块按职责组织实现。
外部继续使用 `crate::character`、`crate::booth` 和 `crate::gui::booth`，
不依赖内部文件布局。子模块可以访问入口的私有状态；跨子模块辅助方法仅使用
`pub(super)`，不扩大对外 API。

## 角色：`src/character/`

- `loading.rs`：资源加载、角色复制和预览实例创建。
- `appearance.rs`：宠物、装扮、装备和动作选择。
- `preview.rs`：预览绘制。
- `world.rs`：世界坐标变换、角色及宠物绘制、宝石定位。
- `tests.rs`：预览布局和动画姿态回归测试。
- `src/character.rs`：角色类型、配置、状态恢复、动画更新与共享几何辅助函数。

## 展台：`src/booth/`

- `render.rs`：精灵资源缓存与场景渲染。
- `storage.rs`：场景恢复、项目保存、创建、导入和导出。
- `capture.rs`：截图和像素读取。
- `tests.rs`：资源元数据、坐标和透明度回归测试。
- `src/booth.rs`：展台状态、实体管理、预览及共享坐标转换。

## 界面调度与换装：`src/gui/`

- `app.rs`：帧调度、展台与预览的输入分配、偏好保存和通知。
- `style.rs`：预览过渡、独立试穿角色、换装操作和外观回写。
- `style/catalog.rs`：目录索引、多语言搜索和筛选。
- `style/view.rs` 与 `style/view/grid.rs`：分类栏、搜索框与虚拟化网格，向试穿会话返回操作。
- `style/view/info.rs` 与 `style/view/coordinates.rs`：预览信息栏、Info 面板和坐标网格。
- `theme.rs`、`widgets.rs`：主题配色、通用控件、弹层和绘制状态。
- `icons.rs` 与 `thumbnails.rs`：图标路径、缺图回退、白化处理和每帧限量加载的纹理缓存。

## 展台界面：`src/gui/booth/`

- `controls.rs`：标签、按钮、滑块及检查器点击状态。
- `projects.rs`：项目操作与操作结果通知。
- `preferences.rs`：编辑器偏好的应用和读取。
- `pickers.rs`：比例、场景和动画选择面板。
- `interaction.rs`：预览关闭及实体拖动交互。
- `inspector.rs`：检查器布局和属性编辑。
- `tests.rs`：不同窗口尺寸的布局回归测试。
- `src/gui/booth.rs`：界面状态、默认值、主绘制流程和录制调度。

## 其他模块

`animation`、`wardrobe` 和 `equipment` 的内嵌测试分别放入同名目录的
`tests.rs`，通过 `#[cfg(test)] mod tests` 加载，生产构建不包含测试代码。

新增功能优先归入对应职责模块，不按固定行数拆文件，也不要将业务逻辑重新堆入入口。
验证命令：`cargo fmt --check`、`cargo check --tests`、`cargo test`。
部分外观资源回归测试需要数分钟，运行时应留足超时时间。
