<div align="center">

# Meissa Photo Lab

**纯净、高速的开源 RAW 前期预处理工作室**

将相机原始传感器数据转化为更洁净、更高动态范围的标准 Adobe Linear DNG，<br/>
无缝衔接你现有的后期调色工作流。

![Pure Rust](https://img.shields.io/badge/Pure-Rust-CE422B?style=flat-square&logo=rust&logoColor=white)
![Zero C/C++ Deps](https://img.shields.io/badge/C%2FC%2B%2B%20Deps-Zero-2E8B57?style=flat-square)
![Output](https://img.shields.io/badge/Output-Linear%20DNG%201.4-0165DD?style=flat-square)
![License](https://img.shields.io/badge/License-MIT%20%2F%20Apache--2.0-555555?style=flat-square)

[核心特性](#核心特性) · [工作流](#无缝融入现有工作流) · [快速开始](#快速开始) · [完整使用手册](./README_Usage.md)

<br/>

<img src="docs/assets/meissa_gui_preview.png" alt="Meissa Photo Lab Darkroom Interface" width="92%" />

</div>

---

## 为什么选择 Meissa？

Meissa Photo Lab 不试图替代你的主力调色软件，而是专注做好**调色之前的最后一步**：在图像尚未经历色彩压缩与有损变换的**线性 RAW 域**内，完成降噪、双 ISO 动态范围融合、超像素下采样与镜头光学修正，最终输出完整保留白平衡、色彩矩阵与 EXIF 的 **Linear DNG 1.4**。

无需配置庞大的外部运行库，无需云端上传——整套引擎、命令行与暗房桌面端均以 **100% 纯 Rust** 构建，零 C/C++ 依赖，开箱即用。

---

## 核心特性

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>RAW Denoise · 传感器域降噪</h3>
      在去马赛克与色彩转换之前直接处理 RAW 噪声，并重建单通道高光溢出。内置零依赖经典引擎开箱即用，同时支持即插即用加载开源 <b>ONNX</b> 神经网络模型。
    </td>
    <td width="50%" valign="top">
      <h3>Bayer Super Pixel · 原生超像素</h3>
      直接将 2×2 Bayer 单元合成为线性 RGB，从源头杜绝去马赛克伪彩与摩尔纹；提供质心相位对齐、绿平衡校正与孤立坏点抑制。
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>Magic Lantern Dual ISO · 一键双 ISO</h3>
      自动识别魔灯双 ISO 相位与曝光差，完成稳健标定、缺失行重建与全分辨率 HDR 融合，充分释放佳能机身隐藏动态范围。
    </td>
    <td width="50%" valign="top">
      <h3>Lensfun 光学校正 · 物理线性顺序</h3>
      原生解析开源 Lensfun 数据库，先在线性域校正暗角，再通过单次高质量重采样同步完成几何畸变与横向色差（TCA）修正。
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>专注暗房界面 · 零干扰交互</h3>
      参考 <b>LightCraft</b> 暗房美学设计的原生桌面应用，内置 Charcoal / Midnight / Silver 三套主题、实时直方图、分屏对比帘幕与批处理队列；全部参数解释收于鼠标悬浮提示。
    </td>
    <td width="50%" valign="top">
      <h3>标准 Linear DNG 1.4 · 专业交接</h3>
      支持 16-bit 整型与 32-bit 浮点输出，完整写入色彩矩阵、白平衡、噪声模型与 EXIF 元数据，可直接导入 Lightroom、Capture One、Darktable 或 DaVinci Resolve。
    </td>
  </tr>
</table>

---

## 无缝融入现有工作流

```text
  Camera RAW                   Meissa Photo Lab                     Linear DNG 1.4
  CR2 / CR3 / NEF              ┌──────────────────────────────┐     16-bit / 32-bit Float
  ARW / ORF / RW2    ───────▶  │  RAW Denoise / Super Pixel   │ ──▶ 保留色彩矩阵与 EXIF
  PEF / DNG / ...              │  Dual ISO HDR  +  Lensfun    │     导入任意后期调色软件
                               └──────────────────────────────┘
```

> **设计原则**：`Super Pixel` 与 `Dual ISO` 在物理路径上严格互斥——避免双 ISO 交错行被直接降采样破坏细节；`Auto` 模式会根据 RAW 自动路由到最合适的管线。

---

## 快速开始

### 启动桌面端暗房

```bash
# 直接体验内置 3 张 14-bit 示例 RAW（标准色卡 / 3EV 魔灯 Dual ISO / 高 ISO 夜景）
cargo run --release -p meissa-gui -- --demo

# 启动空工作区并拖入你自己的 RAW 文件
cargo run --release -p meissa-gui
```

### 命令行一键预处理

```bash
cargo build --release -p meissa-cli

# 自动识别单 ISO / Dual ISO 并输出标准 Linear DNG
./target/release/meissa process photo.CR2 -o photo_clean.dng
```

> **需要完整参数与进阶配置？**
> 请阅读 [**完整使用手册（README_Usage.md）**](./README_Usage.md)，包含全部 CLI 参数示例、GUI 快捷键、自定义 ONNX 开源模型接入、Lensfun 数据库配置与管线技术说明。

---

## 项目结构

| Crate | 定位 | 说明 |
| :--- | :--- | :--- |
| [`meissa-core`](https://github.com/shixyuu/meissa-RAW-core) | 独立核心库 | 独立仓库 [`meissa-RAW-core`](https://github.com/shixyuu/meissa-RAW-core)（Git 依赖 `tag = "v0.1.0"`）：RAW 解码、Super Pixel、RAW Denoise（经典 + ONNX）、Dual ISO、Lensfun、Linear DNG 编码 |
| [`meissa-cli`](crates/meissa-cli) | 命令行工具 | `inspect` / `process` / `batch` 多线程批处理与 JSON 输出 |
| [`meissa-gui`](crates/meissa-gui) | 桌面端暗房 | 纯 Rust 原生 UI，支持实时预览、分屏对比与队列导出 |

---

## 许可与致谢

本项目采用 **MIT / Apache-2.0** 双许可开源。

- 界面美学与暗房布局参考自 [LightCraft](https://github.com/storytold/lightcraft)
- 底层能力基于开源生态：`rawler`、`tract-onnx`、`egui / eframe` 与 [Lensfun](https://lensfun.github.io/) 镜头数据库
