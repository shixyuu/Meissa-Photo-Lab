# Meissa Photo Lab

Meissa Photo Lab 是一个面向前期预处理的纯 Rust RAW 图像处理工具集，包含核心成像库 `meissa-core`、命令行工具 `meissa-cli`（二进制名 `meissa`）以及参考 **LightCraft**（`storytold/lightcraft`）暗房界面设计的纯 Rust 桌面端 GUI `meissa-gui`（基于 `egui`/`eframe 0.38`）。

## 核心功能

- **多格式 RAW 解码**（纯 Rust `rawler 0.8`，零 C/C++ 依赖）：解码 CR2、CR3、DNG、NEF、ARW、ORF、RW2、PEF 等 Bayer CFA RAW 文件，自动提取黑/白电平、分相位光学黑边、白平衡、色彩矩阵和基础 EXIF。
- **Bayer Super Pixel（超像素）**：
  - 将每个 2×2 Bayer 单元直接合并为 `(H/2, W/2)` 线性 RGB，无跨通道去马赛克伪彩。
  - 支持 `Exact` 直接合并与 `CentroidAligned`（9/16, 3/16, 3/16, 1/16 双线性相位对齐，消除 R/B 与 G 的半像素偏移）。
  - 可选 `green_balance`（Gr/Gb 绿平衡校正）与 `hot_pixel_filter`（同色 4 邻域孤立坏点抑制）。
- **RAW Denoise（RAW 域联合降噪与去马赛克）**（`crates/meissa-core/src/denoise/`）：
  - **内置纯 Rust 经典引擎（开箱即用，无需外部模型）**：
    - 在未截断负值的归一化 Bayer 域自动估计泊松-高斯噪声参数（`read_sigma` / `shot_gain`），并写入 DNG `NoiseProfile` 标签（`51041`）。
    - 4 通道广义 Anscombe 方差稳定变换（GAT）+ 联合 4 通道 Non-Local Means 块相似降噪，亮度/色度独立调节。
    - **RCD（Ratio Corrected Demosaicing）** 比例校正去马赛克 + 棋盘格消除 + **Inpaint Opposed** 单通道高光重建。
  - **可插拔纯 Rust ONNX 神经网络引擎**（基于 `tract-onnx`，Cargo feature `onnx` 默认开启，零 C++ 运行时依赖）：
    - 支持 3 种开源 RAW 模型张量契约：`Bayer4ChJointDemosaic`（DemosaicNet / RawNIND）、`Bayer4ChDenoise`（NAFNet-RAW / SIDD-RAW）和 `LinearRgbDenoise`（TreeNet / RawForge）。
    - 支持可选噪声图通道、白平衡/gamma/sqrt 预后处理、`<model>.json` sidecar 配置，以及分块反射填充 + 升余弦羽化无缝拼接。
    - 模型导出模板见 `scripts/export_onnx_template.py`。
- **纯 Rust Lensfun 光学镜头校正**（`crates/meissa-core/src/lensfun/`）：
  - 使用 `quick-xml` 直接解析开源 Lensfun v1/v2 XML 数据库（支持目录自动扫描与指定路径）。
  - 机身/镜头模糊匹配、等效系数换算、焦距与焦距×光圈双线性插值。
  - 物理正确线性顺序：先在畸变坐标上执行**暗角校正**（`pa` 模型，半对角线归一化并按 `crop_scale` 缩放），再通过**单次 Lanczos-3 / Bicubic 重采样**同时完成**畸变校正**（`poly3` / `poly5` / `ptlens`，Hugin 短边半高归一化，支持自动裁边缩放）与**横向色差校正（TCA）**（`linear` / `poly3`）。
- **Magic Lantern Dual ISO 解码**（`crates/meissa-core/src/dual_iso/`）：
  - 自动检测 4 种相位与 EV 差、分相位光学黑边 + Huber IRLS 稳健标定、边缘导向 / Catmull-Rom 缺失行插值、三区域 HDR 融合与色差空间中值平滑。
  - 支持 `DualIsoFullRes`（RCD/Malvar）与 `DualIsoDenoise`（全分辨率 HDR + RAW 域降噪）。
- **互斥约束（Dual ISO ⊥ Super Pixel）**：
  - **Dual ISO 与 Super Pixel 不允许同时开启**。Core（`ProcessConfig::validate`）、CLI 与 GUI 三层均强制校验互斥。
  - `Auto` 模式检测到 Dual ISO 时自动路由至全分辨率 `DualIsoFullRes`，单 ISO 时路由至 `SuperPixel`。
- **标准 Adobe Linear DNG 1.4 输出**（`PhotometricInterpretation = 34892`）：
  - 保留 `AsShotNeutral`、`ColorMatrix1/2`、`BaselineExposure`、`NoiseProfile`（`51041`）与 `ExifIFD`。
  - 支持 `U16`（默认，可选 TPDF 抖动）与 `F32`、无压缩（默认）与 RFC 1950 zlib Deflate（`Compression = 8`, `Predictor = 1`），以及可选 `IFD0` 8-bit sRGB 预览缩略图 + `SubIFD` 原图。

## 桌面端 GUI（`meissa-gui`，参考 LightCraft 暗房界面）

- **视觉与布局**：参考 LightCraft（`storytold/lightcraft`）分层暗房配色，提供 `Charcoal`（默认）、`Midnight`、`Silver` 三套主题（`Silver` 保持深色画布边框以便校色）。界面保持极简干净，所有解释性说明统一放在鼠标悬浮提示（Tooltip）中。
- **主要面板**：
  - 顶部工具栏（打开 RAW / 目录 / 内置示例 / 搜索 / 主题切换 / 导出 DNG）
  - 左侧图库边栏（All / Dual ISO / Single ISO / Exported 过滤、目录列表、输出目录选择）
  - 中央画布（极简空状态拖拽卡片、缩略图网格视图、Loupe 缩放平移视图、可拖拽 Before/After 对比帘幕）
  - 底部胶片条与控制条（视图切换、预览 EV 偏移、缩放比例、面板显隐）
  - 右侧工具栏与检查器（固定 RGB/Luma 直方图 + 均分 EXIF 条；`Preprocess` 参数面板、`Info` 元数据面板、`Queue` 导出队列）
- **启动方式**：
  ```bash
  # 启动桌面 GUI
  cargo run --release -p meissa-gui

  # 加载内置 3 张合成 14-bit 示例 RAW（色卡、3EV 魔灯 Dual ISO、高 ISO 夜景）直接体验
  cargo run --release -p meissa-gui -- --demo
  ```
- **快捷键**：`G` 网格、`D` 单图 Loupe、`Y` Before/After 分屏帘幕、`\` 切换原图对比、`←/→` 切换照片、`F6` 胶片条、`F7` 左侧栏、`F8` 右侧检查器、`Ctrl+E` 导出当前 Linear DNG。

## 构建与测试

```bash
# 默认（包含纯 Rust ONNX 推理支持与桌面 GUI）
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release --workspace

# 不包含 ONNX 的轻量纯经典构建
cargo test --workspace --no-default-features
```

## CLI 用法示例

```bash
# 1. 检测 RAW 信息与 Dual ISO 参数
./target/release/meissa inspect photo.CR2 --json

# 2. RAW Denoise（纯 Rust 经典 GAT+NLM+RCD+高光重建）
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
