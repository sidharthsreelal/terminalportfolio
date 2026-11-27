// Site content. Edit this file.
// Markup in strings: {red}..{/} {white}..{/} {dim}..{/} {bold}..{/} {amber}..{/} and {link:URL|label}

pub const USER: &str = "guest";
pub const HOST: &str = "sid";
pub const TAGLINE: &str = "building tools that solve problems i actually have.";
pub const EMAIL: &str = "sidharthsreelal@gmail.com";

/// Phase 2: URL of the chat API. POST {"messages":[{"role","content"}]} -> {"reply":"..."}.
/// Empty means the built-in scripted replies are used.
pub const CHAT_ENDPOINT: &str = "";

pub const BANNER: [&str; 6] = [
    "███████╗██╗██████╗ ███████╗██████╗ ██╗      █████╗ ██╗",
    "██╔════╝██║██╔══██╗██╔════╝██╔══██╗██║     ██╔══██╗██║",
    "███████╗██║██║  ██║███████╗██████╔╝██║     ███████║██║",
    "╚════██║██║██║  ██║╚════██║██╔══██╗██║     ██╔══██║██║",
    "███████║██║██████╔╝███████║██║  ██║███████╗██║  ██║███████╗",
    "╚══════╝╚═╝╚═════╝ ╚══════╝╚═╝  ╚═╝╚══════╝╚═╝  ╚═╝╚══════╝",
];

// TODO: rewrite in your own words.
pub const ABOUT: &[&str] = &[
    "Sidharth Sreelal (sidsrlal)",
    "",
    "I build tools that solve problems I actually have.",
    "Founder of HackTVM, India's first interschool hackathon, run under Hack Club.",
    "Currently focused on systems engineering and cybersecurity.",
];

pub struct Project {
    pub slug: &'static str,
    pub short: &'static str, // list column, max 24 chars
    pub status: &'static str,
    pub summary: &'static str,
    pub stack: &'static [&'static str],
    pub points: &'static [&'static str],
    pub github: &'static str,
    pub demo: &'static str,
}

pub const PROJECTS: &[Project] = &[
    Project {
        slug: "redteam",
        short: "ai idea stress-tester",
        status: "open source",
        summary: "Multi-framework AI critique canvas on Next.js Edge SSE, streaming parallel adversarial analyses into an interactive graph.",
        stack: &["nextjs", "react", "typescript", "react flow", "tailwind"],
        points: &[
            "8 modes: stress test, ooda, first principles, inversion, temporal, pitch, brainstorm, chat",
            "branching react flow canvas with continuation nodes, @-mentions, and synthesis",
            "client-side pdf, docx, and markdown text extraction plus optional google search grounding",
            "edge sse streams with gemini/mistral concurrency queues and quota failover",
        ],
        github: "https://github.com/sidharthsreelal/RedTeam",
        demo: "https://redteam-beta.vercel.app",
    },
    Project {
        slug: "backlight",
        short: "wellness tray app",
        status: "open source",
        summary: "Tauri v2 system-tray wellness companion that hides on close and runs short self-contained breaks.",
        stack: &["tauri", "rust", "typescript", "vite", "python"],
        points: &[
            "4-7-8 breathing circle with 180s auto-complete and rain/ocean/forest soundscape timers",
            "artist music search via a ytmusicapi python bridge and youtube iframe playback",
            "act/cbt chat via groq (llama-3.3-70b) or gemini with 5 therapist personas",
            "local-only mood logs, session history, liked songs, and preferences in localstorage",
        ],
        github: "https://github.com/sidharthsreelal/Backlight",
        demo: "https://back-light.vercel.app/",
    },
    Project {
        slug: "plinth",
        short: "music player",
        status: "open source",
        summary: "Offline Android music player built with Flutter that preserves your folder hierarchy plus a Kotlin home widget.",
        stack: &["flutter", "dart", "kotlin", "just_audio"],
        points: &[
            "recursive folder scanner for mp3, flac, aac, m4a, ogg, wav, and opus",
            "background playback service with play-next queue, sleep timer, and synced lrc lyrics",
            "vinyl playback ui, pins, favourites, listen-time history, and accent themes",
            "native kotlin 4x1 android widget synced via sharedpreferences and mediacontroller",
        ],
        github: "https://github.com/sidharthsreelal/Plinth",
        demo: "",
    },
    Project {
        slug: "imprint",
        short: "semantic file search",
        status: "open source",
        summary: "Local semantic file search daemon in Python: indexes text, PDFs, and images into ChromaDB for Flow Launcher.",
        stack: &["python", "fastapi", "chromadb", "sqlite", "watchdog"],
        points: &[
            "extracts pdf text (pymupdf) and describes images via mistral, gemini, openrouter, or ollama",
            "stores cosine embeddings in persistent chromadb with sqlite mtime caching",
            "runs a watchdog polling observer and fastapi server on port 8000 together",
            "flow launcher plugin for querying plus windows keyring storage for api keys",
        ],
        github: "https://github.com/sidharthsreelal/Imprint",
        demo: "",
    },
    Project {
        slug: "threatdeskos",
        short: "browser soc desktop",
        status: "open source",
        summary: "Zero-backend browser SOC workstation in TypeScript pairing a split-pane terminal shell with draggable desktop windows.",
        stack: &["typescript", "vite", "web crypto", "d3"],
        points: &[
            "8 tools in both cli sub-shells and desktop apps (nvd cve radar, shodan, dns, ssl, feeds)",
            "decay vault encrypts entries via pbkdf2 (310k) + aes-256-gcm and degrades bytes on bad passwords",
            "network visualiser plots cidrs and ips on a d3 world map and asn force graph",
            "client-side hash forge (sha/md5), classical cipher playground, and entropy analyser",
        ],
        github: "https://github.com/sidharthsreelal/ThreatDeskOS",
        demo: "https://threatdesk.vercel.app",
    },
    Project {
        slug: "passcli",
        short: "cli encryption tool",
        status: "open source",
        summary: "Interactive Python CLI that encrypts labeled passwords and local files using Scrypt key derivation and Fernet.",
        stack: &["python", "cryptography"],
        points: &[
            "derives keys via scrypt (n=2^18, r=8, p=1) with a 32-byte random salt",
            "stores verification token and encrypted password map under ~/.passcli/",
            "writes <file>.enc outputs and validates tracked paths in encrypted_files.json",
        ],
        github: "https://github.com/sidharthsreelal/passcli",
        demo: "",
    },
    Project {
        slug: "vaultpad",
        short: "hidden veracrypt calc",
        status: "open source",
        summary: "Tkinter desktop calculator that hides a key-combo gate to mount real or decoy VeraCrypt volumes in the background.",
        stack: &["python", "tkinter", "veracrypt"],
        points: &[
            "working dark-theme calculator with keyboard bindings and arithmetic evaluation",
            "sliding key-combo buffer (default 123456) triggers a masked password prompt",
            "mounts separate real or decoy .hc volumes via veracrypt cli in a daemon thread",
        ],
        github: "https://github.com/sidharthsreelal/VaultPad",
        demo: "",
    },
];

pub const SKILLS: &[(&str, &str)] = &[
    ("languages", "python, typescript, rust"),
    ("frontend", "react, vite"),
    ("tools", "git, tauri"),
    ("focus", "systems, cybersecurity"),
];

pub const CONTACT: &[(&str, &str, &str)] = &[
    ("email", "sidharthsreelal@gmail.com", "mailto:sidharthsreelal@gmail.com"),
    ("github", "github.com/sidharthsreelal", "https://github.com/sidharthsreelal"),
    ("linkedin", "linkedin.com/in/sid-srlal", "https://linkedin.com/in/sid-srlal"),
    ("x", "x.com/sid_srlal", "https://x.com/sid_srlal"),
    ("instagram", "instagram.com/sid_srlal", "https://instagram.com/sid_srlal"),
];
