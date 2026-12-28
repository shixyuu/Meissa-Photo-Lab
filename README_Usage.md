[← 返回项目首页](./README.md)

# Meissa Photo Lab 完整使用手册

本文档包含 Meissa Photo Lab 的构建选项、桌面端 GUI 指南、CLI 参数参考、管线互斥规则、RAW Denoise / ONNX 模型接入、Lensfun 光学校正配置以及 Linear DNG 1.4 输出规范。

## 目录

- [1. 构建与测试](#1-构建与测试)
- [2. 桌面端 GUI 使用指南](#2-桌面端-gui-使用指南)
- [3. CLI 完整用法与参数参考](#3-cli-完整用法与参数参考)
- [4. 处理模式与互斥规则](#4-处理模式与互斥规则)
- [5. RAW Denoise 与自定义 ONNX 模型接入](#5-raw-denoise-与自定义-onnx-模型接入)
- [6. Lensfun 光学校正配置](#6-lensfun-光学校正配置)
- [7. Linear DNG 1.4 输出规范](#7-linear-dng-14-输出规范)

---

## 1. 构建与测试

整个工作区采用 100% 纯 Rust 实现（零 C/C++ 编译依赖），`onnx` Cargo feature 默认开启（基于 `tract-onnx`）。

```bash
# 默认完整构建与测试（含纯 Rust ONNX 推理支持与桌面 GUI）
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release --workspace

# 不包含 ONNX 的轻量纯经典构建
cargo test --workspace --no-default-features
cargo clippy --workspace --all-targets --no-default-features -- -D warnings
```

编译产物位于：

- CLI：`./target/release/meissa`
- 桌面端 GUI：`./target/release/meissa-gui`

---

## 2. 桌面端 GUI 使用指南

`meissa-gui` 基于纯 Rust 的 `egui / eframe 0.38`（`glow` 渲染后端），暗房界面美学与布局参考自 **LightCraft**（`storytold/lightcraft`）。

### 启动选项

```bash
# 启动空工作区（支持拖拽导入 RAW 或文件夹）
cargo run --release -p meissa-gui

# 加载内置 3 张合成 14-bit 示例 RAW（标准色卡 / 3EV 魔灯 Dual ISO / 高 ISO 夜景）
cargo run --release -p meissa-gui -- --demo

# 渲染完成后保存界面截图并退出（适合自动化回归检查）
./target/release/meissa-gui --demo --screenshot preview.png
```

### 界面与主题

- **三套暗房主题**：`Charcoal`（默认）、`Midnight`、`Silver`（`Silver` 保持深色画布边框以减少校色视觉干扰）。
- **极简无干扰交互**：首页与参数面板不堆砌说明文字，所有控件与参数的解释均统一收在**鼠标悬浮提示（Tooltip）**中。
- **面板布局**：
  - **顶部工具栏**：打开 RAW / 打开目录 / 加载内置示例 / 搜索 / 主题切换 / 导出 DNG。
  - **左侧图库边栏**：`All` / `Dual ISO` / `Single ISO` / `Exported` 过滤、目录列表与输出目录选择。
  - **中央画布**：极简空状态拖拽卡片、缩略图网格视图、Loupe 缩放平移视图、可拖拽 Before/After 对比帘幕。
  - **底部胶片条与控制条**：视图切换、预览 EV 偏移、缩放比例与面板显隐。
  - **右侧工具栏与检查器**：固定 RGB/Luma 直方图与均分 EXIF 信息条；`Preprocess` 参数面板、`Info` 元数据面板、`Queue` 导出队列。

### 快捷键速查

| 快捷键 | 功能 |
| :--- | :--- |
| `G` | 切换到缩略图网格视图 |
| `D` | 切换到单图 Loupe 视图 |
| `Y` | 切换到 Before/After 分屏帘幕对比 |
| `\` | 快速切换原图 / 处理后预览 |
| `←` / `→` | 切换上一张 / 下一张照片 |
| `F6` | 显示 / 隐藏底部胶片条 |
| `F7` | 显示 / 隐藏左侧图库边栏 |
| `F8` | 显示 / 隐藏右侧检查器 |
| `Ctrl+E` | 导出当前照片为 Linear DNG |

---

## 3. CLI 完整用法与参数参考

二进制名称为 `meissa`，提供三个子命令：`inspect`、`process` 与 `batch`。

### 常用示例

```bash
# 1. 检测 RAW 元数据、Bayer 排列与 Dual ISO 参数
./target/release/meissa inspect photo.CR2 --json

# 2. RAW Denoise（纯 Rust 经典 GAT + NLM + RCD + 高光重建）
./target/release/meissa process photo.CR2 -o photo_dn.dng \
  --mode raw-denoise --luma-denoise 0.55 --chroma-denoise 0.85

# 3. RAW Denoise（加载自定义开源 ONNX 模型，配合同名 .json sidecar）
./target/release/meissa process photo.CR2 -o photo_ai.dng \
  --mode raw-denoise --onnx-model ./models/rawnind_bayer.onnx

# 4. 魔灯 Dual ISO + RAW Denoise + Lensfun 光学校正
./target/release/meissa process dual.CR2 -o dual_full.dng \
  --mode dual-iso-denoise --bit-depth f32 \
  --lensfun --lensfun-db /usr/share/lensfun/version_2

# 5. Super Pixel（质心相位对齐 + 绿平衡 + 坏点抑制；与 Dual ISO 互斥）
./target/release/meissa process photo.DNG -o photo_sp.dng \
  --mode superpixel --sp-align centroid --green-balance --hot-pixel-filter

# 6. 批量多线程处理
./target/release/meissa batch ./raw_dir -o ./dng_out --recursive --jobs 8 --json
```

支持的输入扩展名：`cr2`、`cr3`、`dng`、`nef`、`arw`、`raf`、`orf`、`rw2`、`pef`、`srw`、`iiq`、`3fr`（实际解码覆盖由纯 Rust `rawler 0.8` 决定）。

### 子命令

| 子命令 | 说明 | 特有选项 |
| :--- | :--- | :--- |
| `inspect <input>` | 检测元数据、Bayer 排列与 Dual ISO 置信度 | `--json` |
| `process <input>` | 处理单张 RAW 并输出 Linear DNG | `-o, --output <path>`（默认 `<input>_linear.dng`）、`--json` 及下方处理参数 |
| `batch <input_dir>` | 批量处理目录下的 RAW 文件 | `-o, --output-dir <dir>`、`--recursive`、`-j, --jobs <N>`、`--json` 及下方处理参数 |

### 通用与输出参数

| 参数 | 可选值 / 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `--mode` | `auto` / `superpixel` / `raw-denoise` / `dual-iso` / `dual-iso-denoise` | `auto` | 处理管线模式（Dual ISO 与 Super Pixel 互斥） |
| `--demosaic` | `rcd` / `malvar` | `rcd` | 全分辨率模式去马赛克算法 |
| `--bit-depth` | `u16` / `f32` | `u16` | 输出 Linear DNG 位深 |
| `--compression` | `none` / `deflate` | `none` | 输出 Linear DNG Strip 压缩方式 |
| `--baseline-exposure` | `<f32>` | 自动 | 覆盖 DNG `BaselineExposure`（EV） |
| `--no-dither` | flag | 关 | 量化为 16-bit 整型时禁用 TPDF 抖动 |
| `--no-preview` | flag | 关 | 不在 IFD0 中嵌入 8-bit sRGB 预览缩略图 |

### Super Pixel 参数

| 参数 | 可选值 / 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `--sp-align` | `exact` / `centroid` | `exact` | 2×2 子像素相位对齐方式 |
| `--green-balance` | flag | 关 | 启用稳健 Gr/Gb 绿平衡校正 |
| `--hot-pixel-filter` | flag | 关 | 启用同色 4 邻域孤立坏点抑制 |
| `--sp-chroma-lowpass` | `<f32>` | `1.0` | Super Pixel 色度高斯低通 sigma（输出像素，白平衡归一化 opponent 空间，G 不动；`0` 关闭）。抑制 R/B 半速率采样无抗混叠导致的伪色 |

### Magic Lantern Dual ISO 参数

| 参数 | 可选值 / 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `--interp` | `edge` / `mean23` | `edge` | Dual ISO 缺失行插值方法 |
| `--chroma-smooth` | `off` / `3x3` / `5x5` | `off` | 色差空间中值平滑窗口 |
| `--force-dual-iso` | flag | 关 | 即使检测置信度低于阈值也强制按 Dual ISO 解码 |
| `--dual-iso-phase` | `0..=3` | 自动 | 手动覆盖高 ISO 亮行相位 |
| `--dual-iso-ev` | `<f32>` | 自动 | 手动覆盖 Dual ISO EV 曝光差（如 `3.0`） |

### RAW Denoise 参数

| 参数 | 可选值 / 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `--luma-denoise` | `0.0..=1.0` | `0.55` | 亮度降噪强度 |
| `--chroma-denoise` | `0.0..=1.0` | `0.80` | 色度降噪强度 |
| `--no-highlight-recon` | flag | 关 | 关闭 Inpaint-Opposed 单通道高光重建 |

### ONNX 神经网络参数（需默认开启 `onnx` feature）

| 参数 | 可选值 / 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `--onnx-model` | `<path>` | 无 | 开源 ONNX RAW 模型路径（自动读取同名 `.json` sidecar） |
| `--onnx-layout` | `bayer-joint` / `bayer-denoise` / `rgb-denoise` | 由 sidecar 或 `bayer-joint` 决定 | 模型张量契约（覆盖 sidecar 设置） |
| `--onnx-noise-map` | flag | 关 | 向输入张量追加归一化噪声图通道 |
| `--onnx-transfer` | `linear` / `gamma22` / `sqrt` | 由 sidecar 或 `linear` 决定 | 推理前后的色调映射条件化 |
| `--onnx-tile-size` | `<usize>` | `128`（或 sidecar） | 输入张量分块边长（须为偶数且 ≥ 16） |
| `--onnx-overlap` | `<usize>` | `16`（或 sidecar） | 相邻分块重叠边距 |

### Lensfun 光学校正参数

| 参数 | 可选值 / 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `--lensfun` | flag | 关 | 启用纯 Rust Lensfun 光学校正 |
| `--lensfun-db` | `<path>` | 自动扫描 | Lensfun XML 文件或目录路径 |
| `--no-vignetting` | flag | 关 | 禁用暗角校正 |
| `--no-distortion` | flag | 关 | 禁用几何畸变校正 |
| `--no-tca` | flag | 关 | 禁用横向色差（TCA）校正 |
| `--no-auto-scale` | flag | 关 | 禁用畸变校正后的自动裁边缩放 |
| `--lens-kernel` | `lanczos3` / `bicubic` | `lanczos3` | 畸变/TCA 单次重采样核 |
| `--lens-model` | `<string>` | EXIF | 覆盖镜头型号以供数据库匹配 |
| `--focal-length` | `<f32>` | EXIF | 覆盖焦距（mm） |
| `--aperture` | `<f32>` | EXIF | 覆盖光圈（f-number） |
| `--crop-factor` | `<f32>` | EXIF | 覆盖传感器等效系数 |

---

## 4. 处理模式与互斥规则

### 互斥约束（Dual ISO ⊥ Super Pixel）

- **Dual ISO 与 Super Pixel 不允许同时开启**。Core（`ProcessConfig::validate`）、CLI 与 GUI 三层均强制执行该约束。
- 在 CLI 中同时传入 `--mode superpixel` 与 `--force-dual-iso`、`--dual-iso-phase` 或 `--dual-iso-ev` 将直接校验失败并退出。
- `auto` 模式会自动检测输入 RAW：
  - 检测到 Dual ISO → 路由至全分辨率 **`DualIsoFullRes`**
  - 单 ISO RAW → 路由至 **`SuperPixel`**

### Bayer Super Pixel（`meissa-RAW-core/src/superpixel.rs`）

- 将每个 2×2 Bayer 单元直接合并为 `(H/2, W/2)` 线性 RGB，无跨通道去马赛克伪彩。
- `exact`：直接合并原始 2×2 单元。
- `centroid`（`CentroidAligned`）：采用 `9/16, 3/16, 3/16, 1/16` 双线性相位对齐，消除 R/B 与 G 的半像素偏移。
- 支持可选 `green_balance`（Gr/Gb 绿平衡校正）、`hot_pixel_filter`（同色 4 邻域孤立坏点抑制）与 `chroma_lowpass`（WB 归一化色差低通滤波）。

### Magic Lantern Dual ISO（`meissa-RAW-core/src/dual_iso/`）

- 自动检测 4 种相位与曝光 EV 差。
- 分相位光学黑边扣除 + Huber IRLS 稳健标定。
- 支持边缘导向（`edge`）与 Catmull-Rom / `mean23` 缺失行插值。
- 三区域 HDR 融合与可选色差空间中值平滑（`3x3` / `5x5`）。
- 提供 `dual-iso`（全分辨率 RCD/Malvar）与 `dual-iso-denoise`（全分辨率 HDR + RAW 域降噪）两种模式。

---

## 5. RAW Denoise 与自定义 ONNX 模型接入

模块位于独立仓库 [`meissa-RAW-core`](https://github.com/shixyuu/meissa-RAW-core) 的 `src/denoise/`，包含内置经典引擎与可插拔 ONNX 引擎。

### 内置纯 Rust 经典引擎（开箱即用，无需外部模型）

1. 在未截断负值的归一化 Bayer 域自动估计泊松-高斯噪声参数（`read_sigma` / `shot_gain`），并写入 DNG `NoiseProfile` 标签（`51041`）。
2. 4 通道广义 Anscombe 方差稳定变换（GAT，负值区域连续线性延拓）+ 多线程联合 4 通道 Non-Local Means 块相似降噪，亮度与色度强度独立调节。
3. **RCD（Ratio Corrected Demosaicing）** 比例校正去马赛克 + 棋盘格消除 + **Inpaint-Opposed** 单通道高光重建。

### 可插拔纯 Rust ONNX 引擎（`tract-onnx`）

无需 C++ ONNX Runtime，支持三种开源 RAW 模型张量契约：

| 布局（CLI / sidecar） | 输入张量 | 输出张量 | 适用模型类型 |
| :--- | :--- | :--- | :--- |
| `bayer-joint` / `Bayer4ChJointDemosaic` | `[1, 4(+1), H/2, W/2]` | `[1, 3, H, W]` | DemosaicNet / RawNIND 等联合降噪去马赛克 |
| `bayer-denoise` / `Bayer4ChDenoise` | `[1, 4(+1), H/2, W/2]` | `[1, 4, H/2, W/2]` | NAFNet-RAW / SIDD-RAW 等 Bayer 域降噪 |
| `rgb-denoise` / `LinearRgbDenoise` | `[1, 3(+1), H, W]` | `[1, 3, H, W]` | TreeNet / RawForge 等线性 RGB 降噪 |

推理过程自动完成**镜像填充 + 升余弦（Hann）羽化分块拼接**，消除分块接缝。

### `<model>.json` Sidecar 配置示例

将同名 JSON 文件放在模型旁（例如 `rawnind_bayer.onnx` 对应 `rawnind_bayer.json`），加载时会自动读取：

```json
{
  "layout": "Bayer4ChJointDemosaic",
  "has_noise_map": true,
  "apply_wb": true,
  "transfer": "Linear",
  "tile_size": 128,
  "tile_overlap": 16,
  "noise_scale": 1.0
}
```

| 字段 | 默认值 | 说明 |
| :--- | :--- | :--- |
| `layout` | （必填） | `Bayer4ChJointDemosaic` / `Bayer4ChDenoise` / `LinearRgbDenoise` |
| `has_noise_map` | `false` | 是否附加常量噪声图通道（`equiv_sigma * noise_scale`） |
| `apply_wb` | `true` | 推理前乘相机白平衡系数、推理后除回 |
| `transfer` | `"Linear"` | `"Linear"` / `"Gamma22"` / `"Sqrt"` |
| `tile_size` | `128` | 输入张量分块大小（偶数且 ≥ 16） |
| `tile_overlap` | `16` | 相邻分块重叠宽度 |
| `noise_scale` | `1.0` | 噪声图通道缩放系数 |

PyTorch 导出模板请参考 [`meissa-RAW-core/scripts/export_onnx_template.py`](https://github.com/shixyuu/meissa-RAW-core/blob/main/scripts/export_onnx_template.py)。

---

## 6. Lensfun 光学校正配置

模块位于独立仓库 [`meissa-RAW-core`](https://github.com/shixyuu/meissa-RAW-core) 的 `src/lensfun/`，使用 `quick-xml` 直接解析开源 Lensfun v1/v2 XML 数据库，零 C/C++ 依赖。

- **数据库发现**：省略 `--lensfun-db` 时自动扫描系统 Lensfun 目录，也可通过 `--lensfun-db` 指定单个 XML 文件或目录。
- **匹配与插值**：机身/镜头模糊匹配、等效系数换算、焦距与焦距 × 光圈双线性插值；EXIF 缺失或识别不准时可通过 `--lens-model`、`--focal-length`、`--aperture`、`--crop-factor` 覆盖。
- **物理正确的线性执行顺序**：
  1. 先在畸变坐标上执行**暗角校正**（`pa` 模型，半对角线归一化并按 `crop_scale` 缩放）。
  2. 再通过**单次 `Lanczos-3` / `Bicubic` 重采样**同时完成**几何畸变校正**（`poly3` / `poly5` / `ptlens`，Hugin 短边半高归一化，支持自动裁边缩放）与**横向色差校正（TCA）**（`linear` / `poly3`）。

---

## 7. Linear DNG 1.4 输出规范

输出符合标准 Adobe Linear DNG 1.4（`PhotometricInterpretation = 34892`），可被 Lightroom、Capture One、Darktable、DaVinci Resolve 等软件直接读取：

- **色彩与元数据**：保留 `AsShotNeutral`、`ColorMatrix1/2`、`BaselineExposure`、`NoiseProfile`（标签 `51041`，`TYPE_DOUBLE`）与 `ExifIFD`。
- **位深与抖动**：`U16`（默认，可选 TPDF 抖动减少量化色阶）或 `F32` 浮点。
- **压缩方式**：无压缩（`none`，默认，兼容性最佳）或 RFC 1950 zlib Deflate（`deflate`，`Compression = 8`, `Predictor = 1`）。
- **预览缩略图**：默认在 `IFD0` 写入 8-bit sRGB 预览图并将线性主图写入 `SubIFD`；传入 `--no-preview` 可关闭。
