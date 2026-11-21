# 换装与袖子问题调查

## 范围与证据限制

- 修改前快照：`f53c289`。
- 原版安装目录只读，Unity 参考工程只读，`vendor/` Spine 库未修改。
- 使用 Il2CppDumper 6.7.46 尝试解析原版 `GameAssembly.dll` 和
  `Super Animal Royale_Data/il2cpp_data/Metadata/global-metadata.dat`。
  元数据前 8 字节为 `a6 81 cf cf c7 7e eb 6f`，不是标准 IL2CPP
  元数据魔数；工具报告 `Metadata file not found or encrypted`。
  因此尚未完成原版方法反编译，也不能据此保证所有换装行为与原版完全一致。
  不应把参考 Unity 工程的实现当作已经验证过的原版实现。

## 已确认的模板错误

参考 Unity 的 `AddAttachmentToCustomSkin` 在处理 `includeFront` 时复用
后层插槽的 `template`，Rust 也沿用了这个行为。然而实际骨骼的 default skin
在左右 `costumes_*_sleeve` 和 `costumes_*_sleeve_front` 插槽中分别提供了
`sleeve_long_template` mesh，前后 mesh 的 deform timeline 身份不同。

把后层 mesh 安装到前层插槽不会让加权顶点自动改绑到前层骨骼；复制后层
timeline 身份也会让前层使用错误的变形关联。这是应用层模板选择错误，
不需要修改 Spine 运行库。

Rust 现在优先查找同名的前层插槽模板（source skin，其次 default skin），
分别复制和重映射前后附件。没有前层模板的附件保留原有回退，避免改变
region 类衣物的既有行为。共享原始模板不作修改。

## 验证

`front_sleeves_retain_their_own_deform_timeline` 使用真实骨骼和棕夹克配置，
验证左右前袖均关联前层模板的 timeline，而不是后袖 timeline，且附件独立复制。
现有全服饰/角色和装备遍历继续覆盖构建、清理和实体隔离。

该结构测试不能替代原版游戏逐动作截图对照；袖子视觉效果仍需在实际
动作、瞄准角度和镜像下验收。完整原版换装还原仍受元数据解析阻碍。
