pub const PHRASES: [(&str, &[&str]); 8] = [
    (
        "code exec",
        &[
            "remote code execution",
            "execute arbitrary",
            "arbitrary code",
            "arbitrary command",
            "code execution",
            "command execution",
            "command injection",
        ],
    ),
    (
        "priv esc",
        &[
            "privilege escalation",
            "escalate privileges",
            "elevate privileges",
            "elevation of privilege",
            "gain root",
            "as root",
        ],
    ),
    (
        "auth bypass",
        &[
            "authentication bypass",
            "authorization bypass",
            "bypass authentication",
            "improper authorization",
            "improper authentication",
            "missing authorization",
        ],
    ),
    (
        "injection",
        &[
            "sql injection",
            "cross-site scripting",
            "(xss)",
            "crlf injection",
        ],
    ),
    (
        "file access",
        &[
            "path traversal",
            "directory traversal",
            "symlink",
            "arbitrary file",
        ],
    ),
    (
        "info leak",
        &[
            "information disclosure",
            "sensitive information",
            "out-of-bounds read",
            "over-read",
            "memory disclosure",
            "information leak",
        ],
    ),
    (
        "memory bug",
        &[
            "buffer overflow",
            "use-after-free",
            "use after free",
            "out-of-bounds write",
            "heap corruption",
            "double free",
            "memory corruption",
        ],
    ),
    (
        "denial",
        &[
            "denial of service",
            "(dos)",
            "crash",
            "infinite loop",
            "exhaustion",
        ],
    ),
];

pub const WEAKNESSES: [(&str, &[u32]); 8] = [
    ("code exec", &[77, 78, 94, 95, 502]),
    ("priv esc", &[250, 269]),
    ("auth bypass", &[284, 285, 287, 306, 862, 863]),
    ("injection", &[79, 89, 93]),
    ("file access", &[22, 59, 73]),
    ("info leak", &[125, 200, 209]),
    ("memory bug", &[119, 120, 121, 122, 190, 415, 416, 787]),
    ("denial", &[400, 401, 476, 617, 674, 770, 835]),
];
