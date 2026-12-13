# Spine 资源

Spine 角色资源目录。每个角色一个子目录，便于后续继续添加角色。

```
assets/spine/
├── pets/                      # 独立宠物骨骼、atlas 和分页图片
├── spring_platform/           # Preview 脚下平台骨骼和贴图
├── umbrellas/                 # 原始未裁切伞 PNG 与生成的 atlas
└── characters/
    └── character_01/          # 第 1 个角色
        ├── skeleton.atlas     # atlas 描述文件（贴图名需与同目录文件一致）
        ├── skeleton.skel.bytes# 二进制骨骼（Spine 4.2.43）
        ├── skeleton.png       # atlas 第 1 页
        └── skeleton_2.png ... # atlas 第 2..N 页
```

## 约定

- 目录名建议使用 `character_01`、`character_02` 这类稳定编号；显示名和实际配置在
  `src/character.rs` 的 `CHARACTERS` 中维护。
- 每个角色使用统一的 `skeleton.*` 命名，避免直接把导出文件名（如 `Character_full`）
  带进代码。
- 当前角色的 atlas 原贴图名为 `Character_full.png` / `Character_full_2.png` ...，已重命名
  并同步修改 `skeleton.atlas` 中的分页文件名。
- 当前角色、宠物和伞资源来自 `../royale-game-mini/raw-unity-project/ExportedProject/Assets/Resources/`。
  角色使用 `characters/Character.skel.skel` 和 `characters/Character_full.atlas.atlas`，
  宠物使用 `pets/mini animals` 的骨骼、图集和贴图，伞使用 `umbrella/full/` 的原图。
- `_emotes.json` 在解包清单末尾保留了 6 个新骨骼仍支持的旧表情，供已有项目继续引用。
- Spine 运行时版本必须与资源版本匹配：当前资源为 Spine **4.2**，对应 `rusty_spine` 0.8。
- 伞 atlas 保留模板尺寸和 linked mesh deform 身份。`tools/import_unity_booth.py` 面向旧版 `../KanadeSA` 目录，运行时会覆盖宠物、伞和表情配置。
- 等级 GEM、影子和水印位于 `assets/booth/`，同目录 `sprites.json` 保存图片导入元数据。
