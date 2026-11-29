---
title: 配合使用的工具
layout: default
parent: 首页
nav_order: 2.6
---

# 配合使用的工具
{: .no_toc }

可与 BlueCaster 配合使用的第三方应用和工具，信息来自其作者或用户在 issue 中的反馈。

{: .warning }
> 这些工具**不属于 BlueCaster**。BlueCaster 项目不制作、不测试，也不提供支持。列在这里只是因为有人报告它们可以与 BlueCaster 配合使用。
>
> - 如果某个工具无法使用、在任一程序更新后失效或引发任何问题，我们概不负责。
> - 请查阅各项目的许可证和文档。
> - 工具出了问题，请先向该工具的项目反馈。

## 目录
{: .no_toc .text-delta }

1. TOC
{:toc}

## 应用和工具

| 工具 | 与 BlueCaster 配合的功能 | 要求 | 许可证 | 报告者 |
|:--|:--|:--|:--|:--|
| [EncoDeck](https://github.com/TIANLI0/EncoDeck) | 适用于 OPPO、Sony、HUAWEI、Xiaomi 等品牌的耳塞和耳机控制（[详情](#encodeck)） | EncoDeck 1.11.0 或更高版本 | GPL-3.0 | 其作者，[#194](https://github.com/SeiyaFunaokaJP/BlueCaster/issues/194) |

### EncoDeck

- 耳塞和耳机控制：电量、降噪、EQ 和手势。
- 作为第二个客户端连接到核心的管道。EncoDeck 由此可以：
  - 显示串流状态和编解码器，
  - 启动和停止配置文件，
  - 设置 AVRCP 音量，
  - 协助分配 WinUSB。
- 耳机设置通过 RFCOMM 直通，经由 BlueCaster 自己的蓝牙链路传输。
- RFCOMM 直通需要 BlueCaster 2.0.2-beta.10 或更高版本，目前只在模拟器中试过。

## 添加工具

制作或发现了可与 BlueCaster 配合使用的工具？请在 [issue](https://github.com/SeiyaFunaokaJP/BlueCaster/issues) 中告诉我们：

- 工具名称和链接，
- 许可证，
- 它能与 BlueCaster 配合做什么，
- 你试过的版本。

列在这里并不代表我们评测或认可该工具。

## 致工具作者

工具与 BlueCaster 窗口一样，通过每个用户独有的命名管道与核心通信。**[集成（IPC）](integration)** 介绍了：

- 协议，
- 供工具使用的方法，
- RFCOMM 直通，
- 兼容性规则（功能检查、3.0.0 中管道的改名）。

{: .note }
协议和核心在不同版本之间仍可能发生变化。
