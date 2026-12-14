# 核心模块职责

模块入口保留数据类型、状态和主要调度逻辑，子模块按职责组织实现。
外部继续使用 `crate::character`、`crate::booth` 和 `crate::gui::app`，
不依赖内部文件布局。子模块可以访问入口的私有状态。跨子模块辅助方法优先限制在父模块或 `crate::gui` 的可见范围内。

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
- `psd.rs` 在主线程生成分层快照，后台写入 PSD、图册和索引。
- `tests.rs`：资源元数据、坐标和透明度回归测试。
- `src/booth.rs`：展台状态、实体管理、预览及共享坐标转换。

## 界面调度与换装 `src/gui/`

- `app.rs` 管理大厅、照相亭、隐藏界面和独立换装会话。`app/` 中的 `autosave.rs`、`presentation.rs` 和 `feedback.rs` 分别负责设置保存、场景合成与交互反馈。`verify.rs` 驱动图形和项目回归。
- `design.rs`、`layout.rs` 和 `platform.rs` 定义色板、九宫格边界、逻辑布局和窗口尺寸约束。
- `frame.rs` 记录绘制命令和命中区。`interaction.rs` 处理滚动、焦点、滑块和按下释放。`message.rs` 定义事件。
- `update.rs` 应用编辑指令。`update/projects.rs` 管理项目工作流，`update/output.rs` 启动照片、动图和分层导出。
- `jobs.rs` 通过有界通道返回文件操作结果。`textures.rs` 在后台解码，主线程限量上传纹理。`render.rs` 负责 GPU 绘制和局部遮罩模糊。
- `lobby.rs`、`hub.rs`、`settings.rs`、`dialogs.rs` 分别负责动态背景、项目大厅、设置、确认与选择器。
- `studio.rs` 和 `studio/` 负责画布布局、人物面板、场景、拖动和输出控件。
- `style.rs` 管理独立预览和外观回写。`style/` 负责本地化搜索、稀有度排序、分类和可见网格。

## 其他模块

`animation`、`wardrobe` 和 `equipment` 的内嵌测试分别放入同名目录的
`tests.rs`，通过 `#[cfg(test)] mod tests` 加载，生产构建不包含测试代码。

新增功能优先归入对应职责模块，不按固定行数拆文件，也不要将业务逻辑重新堆入入口。
验证使用 `cargo fmt --check`、`cargo clippy --locked --offline -- -D warnings` 和 `cargo test --locked --offline`。
部分外观资源回归测试需要数分钟，运行时应留足超时时间。
