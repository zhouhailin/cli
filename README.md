# cli — 跨平台开发环境一键安装工具

[![CI](https://github.com/zhouhailin/cli/actions/workflows/ci.yml/badge.svg)](https://github.com/zhouhailin/cli/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zhouhailin/cli)](https://github.com/zhouhailin/cli/releases)

一条命令安装并管理 Java / Node.js / Go / Maven 等开发环境，支持多版本共存与一键切换，自动注入 PATH，无需手动配置环境变量。

## 功能特性

- **多工具支持**：Java（6 大发行版）、Node.js、Go、Maven、Rust (rustup)、Conda (Miniconda/Anaconda)
- **多版本共存**：同一工具可安装多个版本，`use` 命令一键切换
- **实时版本解析**：下载地址与最新补丁版本每次运行时从官方 API 拉取，永远装到最新
- **官方渠道直链**：华为云镜像、阿里 OSS、阿里云 Node.js 镜像、Apache 等官方源，国内可达
- **SHA-256 完整性校验**：毕昇 JDK 自动校验，防止下载损坏或被篡改
- **下载自动重试**：网络失败自动退避重试 3 次
- **跨平台**：macOS / Linux / Windows（x86_64 / aarch64）
- **PATH 自动注入**：安装后自动写入 shell 配置文件（`.zshrc` / `.bashrc`）
- **调试日志**：`CLI_DEBUG=true` 或 `DEVKIT_DEBUG=true` 输出完整下载安装过程
- **help 系统信息**：`cli` 无参数或 help 时，在版本下方展示本机系统（macOS/Linux/Windows，麒麟系统含 SP/代号）
- **系统镜像下载**：查询并下载阿里云镜像的 Linux ISO（9 个系统，交互选择版本）
- **离线部署**：`CLI_OFFLINE=true` 时仅使用本地缓存安装，配合 `cli download` 预热可在内网/离线环境部署

## 安装

从 [Releases 页面](https://github.com/zhouhailin/cli/releases) 下载对应平台的二进制：

| 平台 | 文件 |
|------|------|
| Linux x86_64 | `cli-linux-x64` |
| Linux aarch64 | `cli-linux-arm64` |
| macOS x86_64 | `cli-macos-x64` |
| macOS aarch64 | `cli-macos-arm64` |
| Windows x86_64 | `cli-windows-x64.exe` |

> Linux 二进制为 **musl 静态编译**，不依赖系统 glibc，可在 CentOS 7 等旧版本 Linux 上直接运行。

macOS / Linux 赋予执行权限后即可使用：

```bash
chmod +x cli-macos-arm64
sudo mv cli-macos-arm64 /usr/local/bin/cli
```

## 快速开始

```bash
# 不带参数：弹出工具列表交互选择（Java / Node.js / Go / Maven / Maven Daemon (mvnd) / Rust (rustup) / Conda (Miniconda/Anaconda) / 自更新）
cli install

# 交互式安装 Java（选择发行版与版本）
cli install java

# 交互式安装 Node.js
cli install node

# 查看已安装的工具
cli list

# 切换 Java 版本
cli use java 21
```

安装完成后重新打开终端（或 `source ~/.zshrc`），即可直接使用 `java`、`node`、`go`、`mvn` 等命令。

## 命令详解

所有子命令支持唯一前缀缩写（如 `cli i` 等价 `cli install`，`cli up` 等价 `cli update`）；前缀有歧义时（如 `cli u`）会报错，需补全命令名。

### `cli install [tool] [version]`

交互式安装工具，支持：`java`、`node`、`go`、`maven`、`mvnd`、`rust`、`conda`。

- **不带参数**：弹出工具列表交互选择（Java / Node.js / Go / Maven / Maven Daemon (mvnd) / Rust (rustup) / Conda (Miniconda/Anaconda) / 自更新）；非终端环境会提示 `请指定工具名，例如: cli install java`
- **显式指定版本**：如 `cli install node v22.11.0` 直接安装该版本（不填则交互选择）
- **java**：先选择 JDK 发行版，再选择大版本（8/11/17/21/25 视发行版而定），下载时实时解析最新补丁版本
- **node / go / maven / mvnd**：从官方 API 拉取版本列表交互选择
- **rust**：通过 rustup 安装到 `<根目录>/rustup` 与 `<根目录>/cargo`；交互选择阿里源（国内加速）或官方源，阿里源自动配置 `RUSTUP_UPDATE_ROOT`/`RUSTUP_DIST_SERVER` 镜像
- **conda**：交互选择发行版（Miniconda 轻量 / Anaconda 完整版约 1GB）与下载源（清华 TUNA 镜像国内加速 / 官方源），静默安装到 `<根目录>/conda/<发行版>`；自动执行 `conda init`（写入 conda 自管的初始化块）、关闭 base 自动激活（`auto_activate_base=false`）并接受 Anaconda 官方渠道 ToS；安装包 latest 版本，下载缓存在 `<根目录>/cache`。Linux aarch64 无官方安装包暂不支持；卸载后 `~/.bashrc`/`~/.zshrc` 中 conda 自管的 `conda initialize` 块需手动删除

安装流程：下载（带重试）→ SHA-256 校验（毕昇）→ 解压 → 剥离单顶层目录 → 注册配置 → 注入 PATH。

### `cli uninstall [tool] [version]`

卸载已安装的工具版本：删除安装目录、配置注册、current 链接；该工具最后一个版本被卸载时，同时清理 shell 配置文件中的 PATH/JAVA_HOME 注入。

- `cli uninstall java 17`：直接卸载指定版本
- `cli uninstall java`：卸载 java（多版本时交互选择）
- 无参数：交互选择工具和版本
- 删除前会确认，取消则不动作；cache 中下载的压缩包保留

### `cli download [tool] [version]`

下载工具压缩包到缓存目录并更新版本清单（不安装），用于离线部署预热，支持：`java`、`node`、`go`、`maven`、`mvnd`。

```bash
cli download node v22.11.0   # 直接指定工具与版本
cli download node            # 交互选择版本
cli download                 # 交互选择工具与版本
```

下载完成后打印缓存就绪信息与清单路径；预热得到的缓存目录拷贝到离线机器即可配合离线模式安装。

### `cli update`

检查 GitHub Releases 最新版并自动替换自身二进制（Linux/macOS 原子替换，Windows 提示手动替换）：

```bash
cli update
```

也可通过 `cli install` 列表中的“自更新”入口进入。

### `cli use <tool> [version]`

切换已安装版本的激活状态（不填版本则交互选择）：

```bash
cli use java 17      # 直接指定
cli use node         # 交互选择
```

### `cli list`

列出所有已安装工具与版本，标记当前激活版本。

### `cli os <subcommand>`

查询并下载阿里云开发者镜像的操作系统 ISO（almalinux / ubuntu / centos / rockylinux / anolis / deepin / archlinux / openSUSE / centos-arch）：

- `cli os list`：列出所有可用系统名
- `cli os info [系统名]`：列出该系统全部镜像（版本 / 大小 / 更新时间 / 下载链接）；不填系统名时交互选择
- `cli os download [系统名] [--version <版本>] [-o <目录>]`：下载 ISO 到指定目录（默认当前目录）；不填系统名时交互选择；不填 `--version` 时交互选择，非终端环境必须显式指定；文件已存在时交互选择覆盖 / 跳过 / 重命名（非终端自动跳过）
- 下载完成后尝试按镜像记录中的 MD5SUMS 做校验；校验文件拉取失败或未收录时仅警告（API 数据不完整时降级）

### `cli version`

显示版本号、平台与根目录。

## 支持的 Java 发行版

| 发行版 | 下载渠道 | 支持版本 | 平台限制 |
|--------|---------|---------|---------|
| Dragonwell（阿里） | 官方 releases.json（OSS 优先） | 8 / 11 / 17 / 21 / 25 | 不支持 macOS |
| Bisheng 毕昇（华为） | 鲲鹏官网 API + 华为云镜像 | 8 / 11 / 17 / 21 | 仅 Linux |
| Temurin（Eclipse Adoptium） | Adoptium API | 8 / 11 / 21 | - |
| Zulu（Azul） | Azul API | 8 / 11 / 21 | - |
| Liberica（BellSoft） | BellSoft API | 8 / 11 / 21 | - |
| Kona（腾讯） | GitHub Releases | 8 / 11 / 17 / 21 | - |

## 环境变量

| 变量 | 说明 |
|------|------|
| `DEVKIT_ROOT` | 自定义安装根目录（默认 Linux `/opt/.devkit`，macOS/Windows `~/.devkit`），适合多环境隔离或 CI 测试 |
| `DEVKIT_CACHE_DIR` | 压缩包缓存目录（默认 `<根目录>/cache`），便于离线分发 |
| `CLI_DEBUG=true` | 输出调试日志到 stderr：下载地址、文件字节数、SHA-256 校验、解压与安装路径等 |
| `DEVKIT_DEBUG=true` | 与 `CLI_DEBUG` 等价，任一为 `true` 即启用调试日志 |
| `DEVKIT_MIRROR_API` | 阿里云镜像 API 基址覆盖（默认 `https://developer.aliyun.com/developer/api/mirror/image`），测试用 |
| `CLI_OFFLINE=true` | 启用离线模式（不访问网络，仅使用本地缓存安装） |
| `DEVKIT_OFFLINE=true` | 与 `CLI_OFFLINE` 等价，任一启用即离线 |
| `RUSTUP_HOME` | rustup 主目录（安装 Rust 后注入 `<根目录>/rustup`） |
| `CARGO_HOME` | cargo 主目录（安装 Rust 后注入 `<根目录>/cargo`） |
| `CONDA_HOME` | conda 主目录（安装 Conda 后注入 `<根目录>/conda`） |

```bash
DEVKIT_ROOT=/data/devkit cli install java    # 安装到自定义目录
CLI_DEBUG=true cli install node              # 观察完整下载过程
DEVKIT_DEBUG=true cli install node            # 等价写法
```

## 离线部署

离线环境安装：设置 `CLI_OFFLINE=true`（或 `DEVKIT_OFFLINE=true`）后，cli 不访问网络，仅使用本地缓存安装（支持 java/node/go/maven/mvnd）。

1. 在联网机器预热缓存（每个需要离线安装的工具+版本执行一次）：

   ```bash
   cli download node v22.11.0
   ```

2. 将缓存目录拷贝到离线机器（默认 `<devkit根>/cache`，可用 `DEVKIT_CACHE_DIR` 指定共享目录）：

   ```bash
   cp -r <缓存目录> <离线机器>
   ```

3. 离线机器安装：

   ```bash
   CLI_OFFLINE=true cli install node v22.11.0
   ```

离线安装时对缓存文件做 SHA-256 完整性校验；缓存缺失或损坏会提示用 `cli download` 预热。

离线模式不支持 rust、conda、os download、cli download、cli update。

## 目录结构

```
~/.devkit/            # macOS / Windows 默认；Linux 默认为 /opt/.devkit
├── config.json          # 已安装工具与激活版本记录
├── cache/               # 下载的归档文件
├── <tool>/<version>/    # 各工具安装目录
└── current/<tool>/      # 指向当前激活版本的软链（PATH 注入点）
```

> Linux 默认安装根目录为 `/opt/.devkit`：原有 `~/.devkit` 数据可通过 `DEVKIT_ROOT=$HOME/.devkit` 继续访问，或自行迁移（如 `sudo mv ~/.devkit /opt/.devkit`）。普通用户无 `/opt` 写权限时，请使用 `sudo` 运行或设置 `DEVKIT_ROOT`。

## 从源码构建

```bash
git clone git@github.com:zhouhailin/cli.git
cd cli
cargo build --release
./target/release/cli --help
```

## 开发与发布

- **测试**：`cargo test`（91 个单元与集成测试），`cargo clippy --all-targets -- -D warnings`，`cargo fmt --check`
- **CI**：推送 `main` 或发起 PR 自动运行 test / clippy / fmt（[ci.yml](.github/workflows/ci.yml)）
- **发布**：打 tag 自动构建 5 平台二进制并创建 GitHub Release（[release.yml](.github/workflows/release.yml)）：

```bash
git tag v0.1.0 && git push origin v0.1.0
```

发布前自动执行测试门禁，失败则不发布；Release 自动附带自上个 tag 起的变更日志。
