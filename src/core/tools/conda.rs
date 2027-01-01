//! Conda 安装支持：Miniconda / Anaconda 双发行版，官方源 / 清华 TUNA 镜像双源，
//! 安装到 devkit 目录并执行 conda init + ToS 接受

use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::core::interact::{is_interactive, select};
use crate::core::platform::{Arch, Os, Platform};

/// Miniconda 官方源目录
pub const MINICONDA_OFFICIAL_BASE: &str = "https://repo.anaconda.com/miniconda";
/// Anaconda 官方源目录
pub const ANACONDA_OFFICIAL_BASE: &str = "https://repo.anaconda.com/archive";
/// Miniconda 清华 TUNA 镜像目录
pub const MINICONDA_TSINGHUA_BASE: &str = "https://mirrors.tuna.tsinghua.edu.cn/anaconda/miniconda";
/// Anaconda 清华 TUNA 镜像目录
pub const ANACONDA_TSINGHUA_BASE: &str = "https://mirrors.tuna.tsinghua.edu.cn/anaconda/archive";

/// Conda 发行版
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CondaDist {
    Miniconda,
    Anaconda,
}

impl CondaDist {
    /// 内部标识（同时作为 config.json 中的"版本"条目与安装子目录名）
    pub fn id(self) -> &'static str {
        match self {
            CondaDist::Miniconda => "miniconda",
            CondaDist::Anaconda => "anaconda",
        }
    }

    /// 发行版中文标签
    pub fn label(self) -> &'static str {
        match self {
            CondaDist::Miniconda => "Miniconda（轻量）",
            CondaDist::Anaconda => "Anaconda（完整版，约 1GB）",
        }
    }

    /// 安装包基础 URL（未拼文件名）
    fn base_url(self, mirror: CondaMirror) -> &'static str {
        match (self, mirror) {
            (CondaDist::Miniconda, CondaMirror::Official) => MINICONDA_OFFICIAL_BASE,
            (CondaDist::Miniconda, CondaMirror::Tsinghua) => MINICONDA_TSINGHUA_BASE,
            (CondaDist::Anaconda, CondaMirror::Official) => ANACONDA_OFFICIAL_BASE,
            (CondaDist::Anaconda, CondaMirror::Tsinghua) => ANACONDA_TSINGHUA_BASE,
        }
    }

    /// 交互选择发行版（Miniconda 在前）；非 TTY 默认 Miniconda
    pub fn choose() -> Result<CondaDist> {
        if !is_interactive() {
            println!("提示: 非交互模式默认安装 Miniconda，可通过交互模式选择 Anaconda");
            return Ok(CondaDist::Miniconda);
        }
        let labels = [CondaDist::Miniconda.label(), CondaDist::Anaconda.label()];
        let idx = select("请选择 Conda 发行版", &labels)?;
        Ok(if idx == 0 {
            CondaDist::Miniconda
        } else {
            println!("提示: Anaconda 完整版安装包约 1GB，下载耗时较长");
            CondaDist::Anaconda
        })
    }
}

/// Conda 下载镜像
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CondaMirror {
    Official,
    Tsinghua,
}

impl CondaMirror {
    /// 镜像中文标签
    pub fn label(self) -> &'static str {
        match self {
            CondaMirror::Official => "官方源",
            CondaMirror::Tsinghua => "清华 TUNA 镜像",
        }
    }

    /// 交互选择镜像（清华在前）；非 TTY 默认清华（国内加速）
    pub fn choose() -> Result<CondaMirror> {
        if !is_interactive() {
            println!("提示: 非交互模式默认使用清华 TUNA 镜像");
            return Ok(CondaMirror::Tsinghua);
        }
        let labels = ["清华 TUNA 镜像（国内加速）", "官方源"];
        let idx = select("请选择 Conda 下载源", &labels)?;
        Ok(if idx == 0 {
            CondaMirror::Tsinghua
        } else {
            CondaMirror::Official
        })
    }
}

/// 安装包文件名（latest）；os/arch 标记遵循 Anaconda 官方命名
pub fn installer_name(dist: CondaDist, platform: &Platform) -> String {
    let os = match platform.os {
        Os::MacOs => "MacOSX",
        _ => "Linux",
    };
    let arch = match platform.arch {
        Arch::Aarch64 if matches!(platform.os, Os::MacOs) => "arm64",
        _ => "x86_64",
    };
    let prefix = match dist {
        CondaDist::Miniconda => "Miniconda3",
        CondaDist::Anaconda => "Anaconda3",
    };
    format!("{prefix}-latest-{os}-{arch}.sh")
}

/// 安装包完整 URL；DEVKIT_CONDA_BASE_URL 非空时整体覆盖（测试钩子，指向 mock 服务器）
pub fn installer_url(dist: CondaDist, mirror: CondaMirror, platform: &Platform) -> String {
    if let Ok(base) = std::env::var("DEVKIT_CONDA_BASE_URL") {
        if !base.is_empty() {
            return format!(
                "{}/{}",
                base.trim_end_matches('/'),
                installer_name(dist, platform)
            );
        }
    }
    format!(
        "{}/{}",
        dist.base_url(mirror),
        installer_name(dist, platform)
    )
}

/// 静默安装命令：-b 批处理（接受协议）-f 覆盖 -p 指定前缀
pub fn install_command(installer_path: &Path, prefix: &Path) -> String {
    format!(
        "bash {} -b -f -p {}",
        installer_path.display(),
        prefix.display()
    )
}

/// conda 主目录：<root>/conda
pub fn conda_home_dir(root: &Path) -> PathBuf {
    root.join("conda")
}

/// 发行版安装目录：<root>/conda/<dist>（与 use 命令 current 链接约定一致）
pub fn dist_dir(root: &Path, dist: CondaDist) -> PathBuf {
    conda_home_dir(root).join(dist.id())
}

/// conda 可执行文件路径；DEVKIT_CONDA_BIN 非空时覆盖（测试钩子）
pub fn conda_bin(root: &Path, dist: CondaDist) -> PathBuf {
    if let Ok(bin) = std::env::var("DEVKIT_CONDA_BIN") {
        if !bin.is_empty() {
            return PathBuf::from(bin);
        }
    }
    dist_dir(root, dist).join("bin").join("conda")
}

/// 已安装检测：<root>/conda/<dist>/bin/conda 存在才算安装完成。
/// 仅目录存在（上次安装失败残留）不算已安装，避免残留目录阻塞重试。
pub fn is_installed(root: &Path, dist: CondaDist) -> bool {
    dist_dir(root, dist).join("bin").join("conda").exists()
}

/// 未完成安装残留检测：<root>/conda 目录存在但任一分发行版 conda 未就位。
pub fn install_residual(root: &Path) -> Option<PathBuf> {
    let home = conda_home_dir(root);
    let any_ready = [CondaDist::Miniconda, CondaDist::Anaconda]
        .iter()
        .any(|d| is_installed(root, *d));
    if home.exists() && !any_ready {
        Some(home)
    } else {
        None
    }
}

/// 清理残留的命令提示
pub fn clean_residual_hint(root: &Path) -> String {
    format!("rm -rf {}", conda_home_dir(root).display())
}

/// 按 $SHELL 映射 conda init 的 shell 参数；未知 shell 返回 None
pub fn conda_init_shell() -> Option<&'static str> {
    let shell = std::env::var("SHELL").unwrap_or_default();
    if shell.ends_with("/zsh") {
        Some("zsh")
    } else if shell.ends_with("/bash") || shell.ends_with("/sh") {
        Some("bash")
    } else {
        None
    }
}

/// 安装后需要执行的 conda 配置命令（conda init 之后）
pub fn post_init_commands(conda_bin: &Path) -> Vec<String> {
    let bin = conda_bin.display();
    vec![
        format!("{bin} config --set auto_activate_base false"),
        format!(
            "{bin} tos accept --override-channels --channel https://repo.anaconda.com/pkgs/main"
        ),
        format!("{bin} tos accept --override-channels --channel https://repo.anaconda.com/pkgs/r"),
    ]
}

/// Anaconda 商业条款要求对 repo.anaconda.com 官方渠道执行 conda tos accept
fn accept_tos(conda_bin: &Path) {
    for cmd in post_init_commands(conda_bin) {
        let status = std::process::Command::new("sh")
            .arg("-c")
            .arg(&cmd)
            .status();
        match status {
            Ok(s) if s.success() => {}
            Ok(s) => {
                let code = s
                    .code()
                    .map(|c| c.to_string())
                    .unwrap_or_else(|| "信号终止".to_string());
                eprintln!("警告: 命令失败（退出码 {code}）: {cmd}，可稍后手动执行");
            }
            Err(e) => eprintln!("警告: 命令无法执行: {cmd}: {e}"),
        }
    }
}

/// 注册 conda 到 config.json 并激活 current 链接（供 cli list / use 使用）
pub fn register_in_config(root: &Path, dist: CondaDist) -> Result<()> {
    use crate::core::config::Config;
    use crate::core::links::set_current_link;
    use crate::core::paths::DevkitPaths;

    let paths = DevkitPaths::with_root(root.to_path_buf());
    let mut config = Config::load(&paths)?;
    config.add_installed("conda", dist.id());
    config.set_active("conda", dist.id());
    config.save(&paths)?;
    let rel_target = format!("../conda/{}", dist.id());
    set_current_link(&paths.current_link("conda"), Path::new(&rel_target))
}

/// 安装 Conda（Miniconda / Anaconda）：选择发行版与镜像 → 下载安装器 → 静默安装
/// → conda init + 关闭 base 自动激活 + 接受 ToS → 持久化 PATH 与环境变量
pub fn install(_hint: Option<&str>) -> Result<()> {
    #[cfg(windows)]
    {
        return Err(anyhow::anyhow!(
            "Windows 暂不支持自动安装 Conda，请手动运行安装包（https://docs.conda.io）"
        ));
    }
    #[cfg(not(windows))]
    {
        use crate::core::download::download;
        use crate::core::shell::{
            inject_env_var, inject_path, print_activation_hint, rc_file_for_shell,
        };

        let paths = crate::core::paths::DevkitPaths::new()?;
        let root = paths.root();
        let platform = Platform::detect();
        if platform.os == Os::Linux && platform.arch == Arch::Aarch64 {
            return Err(anyhow::anyhow!(
                "Anaconda 官方未提供 linux-aarch64 安装包，暂不支持该平台"
            ));
        }
        let dist = CondaDist::choose()?;
        if is_installed(root, dist) {
            return Err(anyhow::anyhow!(
                "{} 已安装于 {}，如需重装请先手动删除该目录与 rc 中相关注入",
                dist.label(),
                dist_dir(root, dist).display()
            ));
        }
        if let Some(residual) = install_residual(root) {
            println!(
                "警告: 检测到上次未完成的安装残留（{}），将尝试继续安装；\n      若安装异常，可先清理后重试：{}",
                residual.display(),
                clean_residual_hint(root)
            );
        }
        let mirror = CondaMirror::choose()?;
        let url = installer_url(dist, mirror, &platform);
        let file = url.rsplit('/').next().unwrap_or_default().to_string();
        let cache_dir = paths.cache_dir();
        std::fs::create_dir_all(&cache_dir)?;
        let installer_path = cache_dir.join(&file);
        println!(
            "开始安装 Conda（{}，{}），安装包: {} ...",
            dist.label(),
            mirror.label(),
            file
        );
        download(&url, &installer_path, None, &format!("conda {}", dist.id()))?;
        let prefix = dist_dir(root, dist);
        let status = std::process::Command::new("sh")
            .arg("-c")
            .arg(install_command(&installer_path, &prefix))
            .status()?;
        if !status.success() {
            let code = status
                .code()
                .map(|c| c.to_string())
                .unwrap_or_else(|| "信号终止".to_string());
            return Err(anyhow::anyhow!(
                "Conda 安装失败，退出码 {code}。常见原因：磁盘空间不足（Anaconda 完整版需数 GB）、\n网络问题或残留损坏。\n可清理后重试：{}",
                clean_residual_hint(root)
            ));
        }
        let bin = conda_bin(root, dist);
        if !bin.exists() {
            return Err(anyhow::anyhow!(
                "安装器执行完成但未找到 conda（{}），安装可能未成功。\n可清理后重试：{}",
                bin.display(),
                clean_residual_hint(root)
            ));
        }
        // conda init：rc 由 conda 自管（conda initialize 块），cli 块另行注入 PATH。
        // shell 为 init 的位置参数（conda 26 移除了安装器式 -b 参数）；</dev/null 防交互阻塞
        let rc_result = rc_file_for_shell();
        if let (Ok(_), Some(shell)) = (&rc_result, conda_init_shell()) {
            let init_cmd = format!("{} init {} </dev/null", bin.display(), shell);
            let init_status = std::process::Command::new("sh")
                .arg("-c")
                .arg(&init_cmd)
                .status();
            match init_status {
                Ok(s) if s.success() => {}
                other => {
                    let reason = match other {
                        Ok(s) => s
                            .code()
                            .map(|c| format!("退出码 {c}"))
                            .unwrap_or_else(|| "信号终止".to_string()),
                        Err(e) => e.to_string(),
                    };
                    eprintln!(
                        "警告: conda init {shell} 失败（{reason}），conda 命令仍可通过 PATH 使用，\n      如需 activate 可手动执行: {}",
                        init_cmd
                    );
                }
            }
        } else {
            println!("提示: 未识别当前 shell，跳过 conda init；conda 命令可通过 PATH 直接使用");
        }
        accept_tos(&bin);
        // 持久化环境变量与 PATH（失败仅警告，不阻断已完成的安装）
        if let Ok(rc) = &rc_result {
            if let Err(e) = inject_env_var(
                rc,
                "CONDA_HOME",
                &conda_home_dir(root).display().to_string(),
            ) {
                eprintln!(
                    "警告: 环境变量 CONDA_HOME 写入 {} 失败: {e}，请手动配置",
                    rc.display()
                );
            }
            if let Err(e) = inject_path(rc, bin.parent().unwrap_or(bin.as_path())) {
                eprintln!("警告: PATH 写入 {} 失败: {e}，请手动配置", rc.display());
            }
        } else if let Err(e) = rc_result {
            eprintln!("警告: {e}");
        }
        // 注册到 config.json 并激活 current 链接（失败仅警告，不阻断已完成的安装）
        if let Err(e) = register_in_config(root, dist) {
            eprintln!("警告: 写入 config.json 失败: {e}，cli list 将不显示 conda");
        }
        println!("Conda（{}）安装完成（{}）", dist.id(), mirror.label());
        println!(
            "已关闭 base 自动激活（auto_activate_base=false），环境用 conda activate <env> 启用"
        );
        print_activation_hint()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;

    fn linux_x64() -> Platform {
        Platform {
            os: Os::Linux,
            arch: Arch::X86_64,
        }
    }

    #[test]
    fn installer_url_official_miniconda() {
        assert_eq!(
            installer_url(CondaDist::Miniconda, CondaMirror::Official, &linux_x64()),
            "https://repo.anaconda.com/miniconda/Miniconda3-latest-Linux-x86_64.sh"
        );
    }

    #[test]
    fn installer_url_official_anaconda() {
        assert_eq!(
            installer_url(CondaDist::Anaconda, CondaMirror::Official, &linux_x64()),
            "https://repo.anaconda.com/archive/Anaconda3-latest-Linux-x86_64.sh"
        );
    }

    #[test]
    fn installer_url_tsinghua_miniconda() {
        assert_eq!(
            installer_url(CondaDist::Miniconda, CondaMirror::Tsinghua, &linux_x64()),
            "https://mirrors.tuna.tsinghua.edu.cn/anaconda/miniconda/Miniconda3-latest-Linux-x86_64.sh"
        );
    }

    #[test]
    fn installer_url_tsinghua_anaconda() {
        assert_eq!(
            installer_url(CondaDist::Anaconda, CondaMirror::Tsinghua, &linux_x64()),
            "https://mirrors.tuna.tsinghua.edu.cn/anaconda/archive/Anaconda3-latest-Linux-x86_64.sh"
        );
    }

    #[test]
    fn installer_name_macos_arm64() {
        let p = Platform {
            os: Os::MacOs,
            arch: Arch::Aarch64,
        };
        assert_eq!(
            installer_name(CondaDist::Miniconda, &p),
            "Miniconda3-latest-MacOSX-arm64.sh"
        );
    }

    #[serial(env)]
    #[test]
    fn installer_url_uses_base_override() {
        std::env::set_var("DEVKIT_CONDA_BASE_URL", "http://127.0.0.1:9/miniconda");
        assert_eq!(
            installer_url(CondaDist::Miniconda, CondaMirror::Official, &linux_x64()),
            "http://127.0.0.1:9/miniconda/Miniconda3-latest-Linux-x86_64.sh"
        );
        std::env::remove_var("DEVKIT_CONDA_BASE_URL");
    }

    #[test]
    fn install_command_silent_batch_prefix() {
        assert_eq!(
            install_command(
                Path::new("/tmp/Miniconda3.sh"),
                Path::new("/root/conda/miniconda")
            ),
            "bash /tmp/Miniconda3.sh -b -f -p /root/conda/miniconda"
        );
    }

    #[test]
    fn dist_dir_under_conda_home() {
        let root = Path::new("/tmp/devkit");
        assert_eq!(conda_home_dir(root), PathBuf::from("/tmp/devkit/conda"));
        assert_eq!(
            dist_dir(root, CondaDist::Miniconda),
            PathBuf::from("/tmp/devkit/conda/miniconda")
        );
        assert_eq!(
            dist_dir(root, CondaDist::Anaconda),
            PathBuf::from("/tmp/devkit/conda/anaconda")
        );
    }

    #[serial(env)]
    #[test]
    fn conda_bin_uses_override_hook() {
        let root = Path::new("/tmp/devkit");
        std::env::set_var("DEVKIT_CONDA_BIN", "/tmp/mock-conda");
        assert_eq!(
            conda_bin(root, CondaDist::Miniconda),
            PathBuf::from("/tmp/mock-conda")
        );
        std::env::remove_var("DEVKIT_CONDA_BIN");
        assert_eq!(
            conda_bin(root, CondaDist::Miniconda),
            PathBuf::from("/tmp/devkit/conda/miniconda/bin/conda")
        );
    }

    #[test]
    fn is_installed_requires_conda_binary() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!is_installed(dir.path(), CondaDist::Miniconda));
        // 仅目录存在（残留/未完成安装）不算已安装
        std::fs::create_dir_all(dir.path().join("conda/miniconda")).unwrap();
        assert!(!is_installed(dir.path(), CondaDist::Miniconda));
        std::fs::create_dir_all(dir.path().join("conda/miniconda/bin")).unwrap();
        std::fs::write(dir.path().join("conda/miniconda/bin/conda"), "").unwrap();
        assert!(is_installed(dir.path(), CondaDist::Miniconda));
        // 其他发行版不受影响
        assert!(!is_installed(dir.path(), CondaDist::Anaconda));
    }

    #[test]
    fn install_residual_detects_incomplete_dir() {
        let dir = tempfile::tempdir().unwrap();
        assert!(install_residual(dir.path()).is_none());
        std::fs::create_dir_all(dir.path().join("conda/miniconda")).unwrap();
        assert_eq!(
            install_residual(dir.path()),
            Some(conda_home_dir(dir.path()))
        );
        std::fs::create_dir_all(dir.path().join("conda/miniconda/bin")).unwrap();
        std::fs::write(dir.path().join("conda/miniconda/bin/conda"), "").unwrap();
        assert!(install_residual(dir.path()).is_none());
    }

    #[serial(env)]
    #[test]
    fn conda_init_shell_maps_zsh_and_bash() {
        std::env::set_var("SHELL", "/bin/zsh");
        assert_eq!(conda_init_shell(), Some("zsh"));
        std::env::set_var("SHELL", "/bin/bash");
        assert_eq!(conda_init_shell(), Some("bash"));
        std::env::set_var("SHELL", "/bin/fish");
        assert_eq!(conda_init_shell(), None);
    }

    #[test]
    fn post_init_commands_include_auto_activate_and_tos() {
        let cmds = post_init_commands(Path::new("/opt/conda/bin/conda"));
        assert_eq!(cmds.len(), 3);
        assert!(cmds[0].contains("config --set auto_activate_base false"));
        assert!(cmds[1].contains(
            "tos accept --override-channels --channel https://repo.anaconda.com/pkgs/main"
        ));
        assert!(cmds[2]
            .contains("tos accept --override-channels --channel https://repo.anaconda.com/pkgs/r"));
    }

    #[test]
    fn register_in_config_records_conda_and_sets_active() {
        use crate::core::config::Config;
        use crate::core::paths::DevkitPaths;

        let dir = tempfile::tempdir().unwrap();
        register_in_config(dir.path(), CondaDist::Miniconda).unwrap();
        let paths = DevkitPaths::with_root(dir.path().to_path_buf());
        let config = Config::load(&paths).unwrap();
        assert_eq!(
            config.installed.get("conda"),
            Some(&vec!["miniconda".to_string()])
        );
        assert_eq!(config.active.get("conda"), Some(&"miniconda".to_string()));
        // 幂等：重复注册不产生重复条目
        register_in_config(dir.path(), CondaDist::Miniconda).unwrap();
        let config = Config::load(&paths).unwrap();
        assert_eq!(
            config.installed.get("conda"),
            Some(&vec!["miniconda".to_string()])
        );
    }

    #[test]
    fn dist_labels_are_chinese() {
        assert!(CondaDist::Miniconda.label().contains("轻量"));
        assert!(CondaDist::Anaconda.label().contains("完整版"));
        assert_eq!(CondaMirror::Official.label(), "官方源");
        assert_eq!(CondaMirror::Tsinghua.label(), "清华 TUNA 镜像");
    }
}
