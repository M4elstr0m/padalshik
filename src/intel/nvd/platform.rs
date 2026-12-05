#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    #[default]
    Any,
    Linux,
    Windows,
    Macos,
    Other,
}

impl Platform {
    pub const STORED: [Self; 4] = [Self::Any, Self::Linux, Self::Windows, Self::Macos];

    pub fn file(self) -> &'static str {
        match self {
            Self::Linux => "products-linux.tsv",
            Self::Windows => "products-windows.tsv",
            Self::Macos => "products-macos.tsv",
            _ => "products-any.tsv",
        }
    }

    pub fn of_host(os: &str) -> Self {
        match os {
            "windows" => Self::Windows,
            "macos" => Self::Macos,
            _ => Self::Linux,
        }
    }

    pub fn of_target(target: &str) -> Self {
        match target {
            "" | "*" | "-" => Self::Any,
            "windows" => Self::Windows,
            "linux" | "linux_kernel" => Self::Linux,
            "macos" | "mac_os" | "mac_os_x" => Self::Macos,
            _ => Self::Other,
        }
    }

    pub fn common(names: impl Iterator<Item = Self>) -> Self {
        let mut found: Option<Self> = None;
        for name in names {
            if found.is_some_and(|earlier| earlier != name) {
                return Self::Any;
            }
            found = Some(name);
        }
        found.unwrap_or_default()
    }

    pub fn of_description(text: &str) -> Self {
        let lower = text.to_lowercase();
        let family = |word: &str, platform| lower.starts_with(word).then_some(platform);
        family("windows", Self::Windows)
            .or_else(|| family("linux", Self::Linux))
            .or_else(|| family("mac", Self::Macos))
            .unwrap_or_default()
    }
}
