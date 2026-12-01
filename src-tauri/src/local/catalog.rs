//! The vision language models cardloader can download and run on the device.
//!
//! Files are pinned to a repository revision and checked against their SHA-256, so what runs is exactly what
//! was tested. The weights are never bundled: each user downloads them from Hugging Face after accepting the
//! model's license.

pub struct ModelFile {
    pub name: &'static str,
    pub url: &'static str,
    pub size: u64,
    pub sha256: &'static str,
}

/// What a model needs beyond its files: how it is run and asked. Everything that differs between models is here,
/// so another model is one more entry in [`MODELS`], starting from [`Profile::GENERAL`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Profile {
    /// Reads small print on the whole card: one question covers every field, and the card's back can come with it.
    /// `false` for a small model, which is asked twice: about the whole card, then about the enlarged part with
    /// the number (`identify`).
    pub whole_card: bool,
    /// Text the model's answer starts with, after the formatted prompt: what turns a thinking model's thinking
    /// off, when llama.cpp's template doesn't.
    pub answer_prefix: &'static str,
    /// `None` is the chat template in the GGUF file. llama.cpp runs no Jinja here: it recognises the templates of
    /// the models it knows, and for a file whose template it doesn't, this names one of its built-in ones
    /// ("chatml", "gemma", "llama3", "mistral-v7", …).
    pub chat_template: Option<&'static str>,
    /// The user's turn written out, with `{prompt}` where the question goes (after its picture markers): for a
    /// model whose chat template llama.cpp's formatter doesn't know at all, such as Gemma 4's `<|turn>` turns.
    /// It ends with the opening of the model's answer. When set, `chat_template` isn't used.
    pub turn: Option<&'static str>,
    /// The context window to run with. A question is short, but each picture takes hundreds to a few thousand
    /// tokens, depending on the model's vision encoder and the picture's size.
    pub context_tokens: u32,
    /// Long edge (px) of the card pictures given to the model. Larger shows more of the small print and takes
    /// more tokens and time.
    pub card_long_edge: u32,
}

impl Profile {
    /// Liquid AI's LFM2.5-VL: over 512 px it tiles the picture, and it reads small print only when it is enlarged.
    pub const LFM: Profile = Profile {
        whole_card: false,
        answer_prefix: "",
        chat_template: None,
        turn: None,
        context_tokens: 4096,
        card_long_edge: 768,
    };

    /// Qwen3.5 thinks before answering unless the answer opens with an empty thought, which its chat template adds
    /// when thinking is off; llama.cpp's built-in (ChatML) template leaves it out.
    pub const QWEN35: Profile = Profile {
        whole_card: true,
        answer_prefix: "<think>\n\n</think>\n\n",
        chat_template: None,
        turn: None,
        context_tokens: 4096,
        card_long_edge: 768,
    };

    /// Where any other model starts: one question about a larger picture, with room for a vision encoder that
    /// spends more tokens on it. Change single fields with `Profile { …, ..Profile::GENERAL }`.
    // None of the models the app ships with uses it: it is for the ones added in a fork.
    #[allow(dead_code)]
    pub const GENERAL: Profile = Profile {
        whole_card: true,
        answer_prefix: "",
        chat_template: None,
        turn: None,
        context_tokens: 8192,
        card_long_edge: 1024,
    };

    /// Google's Gemma 4: turns of its own (`<|turn>user` … `<turn|>`) that the pinned llama.cpp formats only in its
    /// Jinja layer, which the bindings don't run; pictures go before the text, as Google advises. Thinking stays
    /// off without `<|think|>` in a system turn.
    pub const GEMMA4: Profile = Profile {
        turn: Some("<|turn>user\n{prompt}<turn|>\n<|turn>model\n"),
        // At 1600 px it read no more numbers on photos of Magic cards, and took 60% longer.
        ..Profile::GENERAL
    };

    /// Gemma 4 12B opens even an answer without thinking with an empty thought, as its template does.
    pub const GEMMA4_12B: Profile = Profile {
        answer_prefix: "<|channel>thought\n<channel|>",
        ..Profile::GEMMA4
    };
}

/// A written-out user turn (`Profile::turn`) with `message` in it.
#[cfg_attr(not(feature = "local-model"), allow(dead_code))]
pub fn write_turn(turn: &str, message: &str) -> String {
    turn.replace("{prompt}", message)
}

impl Profile {
    /// Whether listing titles can be left to the model (`local::title`): small models make up what buyers pay for.
    pub fn writes_titles(&self) -> bool {
        self.whole_card
    }
}

pub struct ModelSpec {
    pub id: &'static str,
    pub name: &'static str,
    /// "Fast", "Balanced", "Accurate", "Large": where the model sits among the others.
    pub tier: &'static str,
    /// Parameter count as the model card states it, e.g. "450M".
    pub params: &'static str,
    pub description: &'static str,
    /// Memory the loaded model needs, roughly (MB).
    pub memory_mb: u32,
    /// Who made the model, as the license notice names them.
    pub maker: &'static str,
    pub license_name: &'static str,
    pub license_url: &'static str,
    /// The license limits commercial use (LFM: above a revenue threshold).
    pub commercial_limit: bool,
    /// The Hugging Face repository both files come from.
    pub homepage: &'static str,
    pub profile: Profile,
    /// The language model, then its vision projector (mmproj).
    pub model: ModelFile,
    pub mmproj: ModelFile,
}

impl ModelSpec {
    pub fn files(&self) -> [&ModelFile; 2] {
        [&self.model, &self.mmproj]
    }

    pub fn size(&self) -> u64 {
        self.model.size + self.mmproj.size
    }
}

/// The model new installs start with: the id of an entry in [`MODELS`].
pub const DEFAULT_MODEL: &str = "lfm2.5-vl-3b";

const LFM_LICENSE: &str = "LFM Open License v1.0";
const LFM_LICENSE_URL: &str = "https://www.liquid.ai/lfm-license";
const APACHE_LICENSE: &str = "Apache License 2.0";
const APACHE_LICENSE_URL: &str = "https://www.apache.org/licenses/LICENSE-2.0";

/// A file of a Hugging Face repository at a pinned revision.
macro_rules! hf {
    ($repo:literal @ $rev:literal / $file:literal) => {
        concat!(
            "https://huggingface.co/",
            $repo,
            "/resolve/",
            $rev,
            "/",
            $file
        )
    };
}

/// The default first, then smallest first: the order the Settings page and the pickers list them in.
///
/// Another model (any vision model llama.cpp runs, as one GGUF and its `mmproj` in a public Hugging Face
/// repository) is one more entry: `just model-entry <owner/repo>` writes it with the pinned revision, sizes and
/// SHA-256. See "Adding another model" in the README.
pub const MODELS: &[ModelSpec] = &[
    ModelSpec {
        id: "lfm2.5-vl-3b",
        name: "LFM2.5-VL 3B",
        tier: "Accurate",
        params: "3B",
        description: "Liquid AI's largest LFM2.5 vision model (Q4_K_M): the most reliable names and numbers, and the \
                      slowest. Best on a computer with 8 GB of memory or more.",
        memory_mb: 2_500,
        maker: "Liquid AI",
        license_name: LFM_LICENSE,
        license_url: LFM_LICENSE_URL,
        commercial_limit: true,
        homepage: "https://huggingface.co/LiquidAI/LFM2.5-VL-3B-GGUF",
        profile: Profile::LFM,
        model: ModelFile {
            name: "LFM2.5-VL-3B-Q4_K_M.gguf",
            url: hf!("LiquidAI/LFM2.5-VL-3B-GGUF" @ "6f730e9a2c454e8af9adc29db58e638e01e5957f" / "LFM2.5-VL-3B-Q4_K_M.gguf"),
            size: 1_674_455_072,
            sha256: "2436cf4bbac9a16e5dfc7799a140e583c2bc15958f4b24a391f8a8b10ecb8884",
        },
        mmproj: ModelFile {
            name: "mmproj-LFM2.5-VL-3B-Q8_0.gguf",
            url: hf!("LiquidAI/LFM2.5-VL-3B-GGUF" @ "6f730e9a2c454e8af9adc29db58e638e01e5957f" / "mmproj-LFM2.5-VL-3B-Q8_0.gguf"),
            size: 583_109_984,
            sha256: "ecbbe7097f696dba67172738d79c9f01132cdb6c0b457606315e268df3d67e64",
        },
    },
    ModelSpec {
        id: "lfm2.5-vl-450m",
        name: "LFM2.5-VL 450M",
        tier: "Fast",
        params: "450M",
        description: "Liquid AI's smallest vision language model (Q4_K_M). Quick and light; reads names well, \
                      collector numbers less reliably (it can mistake a Magic card's power/toughness for one).",
        memory_mb: 600,
        maker: "Liquid AI",
        license_name: LFM_LICENSE,
        license_url: LFM_LICENSE_URL,
        commercial_limit: true,
        homepage: "https://huggingface.co/LiquidAI/LFM2.5-VL-450M-GGUF",
        profile: Profile::LFM,
        model: ModelFile {
            name: "LFM2.5-VL-450M-Q4_K_M.gguf",
            url: hf!("LiquidAI/LFM2.5-VL-450M-GGUF" @ "1abed04b6fe71314d8c446a1371c03d7c332266d" / "LFM2.5-VL-450M-Q4_K_M.gguf"),
            size: 229_313_568,
            sha256: "1093f1331319199bbcacdbd7ecc9aa6e5678db6b55073948d0f508be90c8ab68",
        },
        mmproj: ModelFile {
            name: "mmproj-LFM2.5-VL-450m-Q8_0.gguf",
            url: hf!("LiquidAI/LFM2.5-VL-450M-GGUF" @ "1abed04b6fe71314d8c446a1371c03d7c332266d" / "mmproj-LFM2.5-VL-450m-Q8_0.gguf"),
            size: 102_815_168,
            sha256: "ebfc428baa37efad8bae93864f914b2634a09009f91ad59f974fe1a1565d8561",
        },
    },
    ModelSpec {
        id: "lfm2.5-vl-1.6b",
        name: "LFM2.5-VL 1.6B",
        tier: "Balanced",
        params: "1.6B",
        description: "The 1.6B model (Q4_K_M): reads names and numbers clearly better than 450M, about 2–3 times \
                      slower. A good balance for most computers.",
        memory_mb: 1_500,
        maker: "Liquid AI",
        license_name: LFM_LICENSE,
        license_url: LFM_LICENSE_URL,
        commercial_limit: true,
        homepage: "https://huggingface.co/LiquidAI/LFM2.5-VL-1.6B-GGUF",
        profile: Profile::LFM,
        model: ModelFile {
            name: "LFM2.5-VL-1.6B-Q4_K_M.gguf",
            url: hf!("LiquidAI/LFM2.5-VL-1.6B-GGUF" @ "36fc16bc95133424921bcc3da009e83b2f23ffb5" / "LFM2.5-VL-1.6B-Q4_K_M.gguf"),
            size: 730_896_256,
            sha256: "aefc3c97c9eb30d9c0dd6af4c38250f5f5106b57c8cf92de7914c7d0a9c94da2",
        },
        mmproj: ModelFile {
            name: "mmproj-LFM2.5-VL-1.6b-Q8_0.gguf",
            url: hf!("LiquidAI/LFM2.5-VL-1.6B-GGUF" @ "36fc16bc95133424921bcc3da009e83b2f23ffb5" / "mmproj-LFM2.5-VL-1.6b-Q8_0.gguf"),
            size: 583_109_888,
            sha256: "2ce89e610c56f3198ece2b86cf61743a08b9307279c89125eb2412ebb908689d",
        },
    },
    ModelSpec {
        id: "qwen3.5-4b",
        name: "Qwen3.5 4B",
        tier: "Accurate",
        params: "4B",
        description: "Alibaba's Qwen3.5 4B (Q4_K_M), under the Apache 2.0 license, which allows commercial use. \
                      Reads the whole card at once, names exactly, and a sports card's number from its back. About \
                      7 s per card on an Apple M4, 16 s with the back: best on a GPU.",
        // Peak RSS on an Apple M4.
        memory_mb: 3_900,
        maker: "Alibaba's Qwen team",
        license_name: APACHE_LICENSE,
        license_url: APACHE_LICENSE_URL,
        commercial_limit: false,
        homepage: "https://huggingface.co/unsloth/Qwen3.5-4B-GGUF",
        profile: Profile::QWEN35,
        model: ModelFile {
            name: "Qwen3.5-4B-Q4_K_M.gguf",
            url: hf!("unsloth/Qwen3.5-4B-GGUF" @ "e87f176479d0855a907a41277aca2f8ee7a09523" / "Qwen3.5-4B-Q4_K_M.gguf"),
            size: 2_740_937_888,
            sha256: "00fe7986ff5f6b463e62455821146049db6f9313603938a70800d1fb69ef11a4",
        },
        // The projector unquantized: quantizing the vision encoder costs reading accuracy.
        mmproj: ModelFile {
            name: "mmproj-F16.gguf",
            url: hf!("unsloth/Qwen3.5-4B-GGUF" @ "e87f176479d0855a907a41277aca2f8ee7a09523" / "mmproj-F16.gguf"),
            size: 672_423_616,
            sha256: "cd88edcf8d031894960bb0c9c5b9b7e1fea6ebee02b9f7ce925a00d12891f864",
        },
    },
    ModelSpec {
        id: "gemma-4-e4b",
        name: "Gemma 4 E4B",
        tier: "Accurate",
        // 4.5B effective parameters, 8B with the embeddings (which is why the file is as large as an 8B model's).
        params: "E4B",
        description: "Google's Gemma 4 E4B (Q4_K_M), under the Apache 2.0 license, which allows commercial use. Reads \
                      the whole card at once (and the back with it when the session reads both sides), names exactly; \
                      it leaves out a number too small to read rather than guess one. About 7 s per card on an Apple \
                      M4: best on a GPU.",
        // Its files plus room to work, as for Qwen3.5 9B: on Metal the peak RSS (4.6 GB) leaves out weights the GPU
        // holds.
        memory_mb: 7_100,
        maker: "Google",
        license_name: APACHE_LICENSE,
        license_url: APACHE_LICENSE_URL,
        commercial_limit: false,
        homepage: "https://huggingface.co/unsloth/gemma-4-E4B-it-GGUF",
        profile: Profile::GEMMA4,
        model: ModelFile {
            name: "gemma-4-E4B-it-Q4_K_M.gguf",
            url: hf!("unsloth/gemma-4-E4B-it-GGUF" @ "bfc15c382204943c3a8fff0c750b94ae2364d7a3" / "gemma-4-E4B-it-Q4_K_M.gguf"),
            size: 4_977_171_584,
            sha256: "85a896a047553e842f25297ee5b031d64ff30147d9c4af17b1e4b394cd1fab87",
        },
        mmproj: ModelFile {
            name: "mmproj-F16.gguf",
            url: hf!("unsloth/gemma-4-E4B-it-GGUF" @ "bfc15c382204943c3a8fff0c750b94ae2364d7a3" / "mmproj-F16.gguf"),
            size: 990_372_672,
            sha256: "ddf46c21d7078e95338cfc22306b19b276a29a5ad089023449dd54d4b6170a51",
        },
    },
    ModelSpec {
        id: "qwen3.5-9b",
        name: "Qwen3.5 9B",
        tier: "Large",
        params: "9B",
        description: "Alibaba's Qwen3.5 9B (Q4_K_M), under the Apache 2.0 license. Like 4B, \
                      and reads more sports card numbers off the back. The slowest: about 14 s per card on an Apple \
                      M4, 22 s with the back. Wants a GPU with 8 GB of memory or more, or a Mac with 16 GB.",
        // Its files plus room to work: what a GPU with its own memory needs. (On Metal the peak RSS, 5.3 GB, leaves
        // out weights the GPU holds.)
        memory_mb: 7_200,
        maker: "Alibaba's Qwen team",
        license_name: APACHE_LICENSE,
        license_url: APACHE_LICENSE_URL,
        commercial_limit: false,
        homepage: "https://huggingface.co/unsloth/Qwen3.5-9B-GGUF",
        profile: Profile::QWEN35,
        model: ModelFile {
            name: "Qwen3.5-9B-Q4_K_M.gguf",
            url: hf!("unsloth/Qwen3.5-9B-GGUF" @ "3885219b6810b007914f3a7950a8d1b469d598a5" / "Qwen3.5-9B-Q4_K_M.gguf"),
            size: 5_680_522_464,
            sha256: "03b74727a860a56338e042c4420bb3f04b2fec5734175f4cb9fa853daf52b7e8",
        },
        mmproj: ModelFile {
            name: "mmproj-F16.gguf",
            url: hf!("unsloth/Qwen3.5-9B-GGUF" @ "3885219b6810b007914f3a7950a8d1b469d598a5" / "mmproj-F16.gguf"),
            size: 918_166_080,
            sha256: "f70dc3509053962b0d0d3ee8a7eacebf5d60aa560cad78254ae8698516ae029f",
        },
    },
    ModelSpec {
        id: "gemma-4-12b",
        name: "Gemma 4 12B",
        tier: "Large",
        params: "12B",
        description: "Google's Gemma 4 12B (Q4_K_M), the largest model here, under the Apache 2.0 license. Reads the \
                      whole card at once, and the back with it when the session reads both sides. Wants a GPU with \
                      10 GB of memory or more, or a Mac with 16 GB. Not measured on test cards yet: compare it with \
                      your own cards first.",
        // An estimate from its files: not measured yet.
        memory_mb: 8_600,
        maker: "Google",
        license_name: APACHE_LICENSE,
        license_url: APACHE_LICENSE_URL,
        commercial_limit: false,
        homepage: "https://huggingface.co/unsloth/gemma-4-12b-it-GGUF",
        profile: Profile::GEMMA4_12B,
        model: ModelFile {
            name: "gemma-4-12b-it-Q4_K_M.gguf",
            url: hf!("unsloth/gemma-4-12b-it-GGUF" @ "fc034cfff751157913579611efad8462ac1be606" / "gemma-4-12b-it-Q4_K_M.gguf"),
            size: 7_121_861_440,
            sha256: "0a270ec9fe6b34f4a0d33992b6135117b484ebc4766ab76b51d4ae8c457e4c42",
        },
        // The projector unquantized, as for Qwen3.5.
        mmproj: ModelFile {
            name: "mmproj-F16.gguf",
            url: hf!("unsloth/gemma-4-12b-it-GGUF" @ "fc034cfff751157913579611efad8462ac1be606" / "mmproj-F16.gguf"),
            size: 175_115_840,
            sha256: "91f086971e56d7a7d8d39e271873fccdb49541bd259d6e02c401a4f1cb7a219e",
        },
    },
];

pub fn find(id: &str) -> Option<&'static ModelSpec> {
    MODELS.iter().find(|m| m.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_consistent() {
        let ids: std::collections::HashSet<_> = MODELS.iter().map(|m| m.id).collect();
        assert_eq!(ids.len(), MODELS.len(), "unique ids");
        assert!(
            find(DEFAULT_MODEL).is_some(),
            "DEFAULT_MODEL is the id of an entry"
        );
        for m in MODELS {
            let id = m.id;
            // The id is the model's folder and part of what a card's record says read it (`local/<id>`).
            assert!(
                !id.is_empty()
                    && id
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || ".-".contains(c)),
                "{id}: an id is lowercase letters, digits, '.' and '-'"
            );
            for f in m.files() {
                assert!(
                    f.url.ends_with(&format!("/{}", f.name)),
                    "{id}: {} isn't the file {}",
                    f.url,
                    f.name
                );
                // Each file comes from the model's own repository, at a pinned revision.
                assert!(
                    f.url.starts_with(&format!("{}/resolve/", m.homepage)),
                    "{id}: {} isn't in the repository {}",
                    f.url,
                    m.homepage
                );
                assert!(
                    f.name.ends_with(".gguf"),
                    "{id}: {} isn't a GGUF file",
                    f.name
                );
                assert!(
                    f.sha256.len() == 64 && f.sha256.chars().all(|c| c.is_ascii_hexdigit()),
                    "{id}: {} needs its SHA-256 (64 hex digits)",
                    f.name
                );
                assert!(f.size > 0, "{id}: {} needs its size in bytes", f.name);
            }
            assert_ne!(
                m.model.name, m.mmproj.name,
                "{id}: the model and its mmproj are two files"
            );
            assert!(
                m.name.ends_with(m.params),
                "{id}: the name \"{}\" ends with its parameter count \"{}\"",
                m.name,
                m.params
            );
            assert!(
                m.homepage.starts_with("https://huggingface.co/"),
                "{id}: the homepage is the Hugging Face repository"
            );
            assert!(
                m.license_url.starts_with("https://"),
                "{id}: the license needs a link"
            );
            assert!(
                m.memory_mb as u64 * 1_000_000 > m.size(),
                "{id}: memory_mb is at least the size of its files"
            );
            assert!(
                m.profile.context_tokens >= 2048,
                "{id}: a picture and its question need a context of 2048 tokens or more"
            );
            assert!(
                m.profile.card_long_edge >= 256,
                "{id}: nothing is readable on a picture that small"
            );
            assert!(
                m.profile.turn.is_none_or(|t| t.contains("{prompt}")),
                "{id}: a written-out turn has {{prompt}} where the question goes"
            );
            assert!(
                m.profile.chat_template != Some(""),
                "{id}: chat_template names a template, or is None"
            );
        }
    }

    /// The models the app ships with are asked exactly as they were measured.
    #[test]
    fn shipped_profiles_are_unchanged() {
        for (id, whole, prefix) in [
            ("lfm2.5-vl-3b", false, ""),
            ("lfm2.5-vl-450m", false, ""),
            ("qwen3.5-4b", true, "<think>\n\n</think>\n\n"),
            ("qwen3.5-9b", true, "<think>\n\n</think>\n\n"),
        ] {
            let p = find(id).unwrap().profile;
            assert_eq!(
                (p.whole_card, p.answer_prefix, p.chat_template, p.turn),
                (whole, prefix, None, None)
            );
            assert_eq!((p.context_tokens, p.card_long_edge), (4096, 768), "{id}");
        }
    }

    #[test]
    fn gemma_4_writes_its_turns_out() {
        let e4b = find("gemma-4-e4b").unwrap().profile;
        assert_eq!(
            write_turn(e4b.turn.unwrap(), "<__media__>\nWhat card?"),
            "<|turn>user\n<__media__>\nWhat card?<turn|>\n<|turn>model\n"
        );
        assert_eq!(e4b.answer_prefix, "");
        let large = find("gemma-4-12b").unwrap().profile;
        assert_eq!(large.turn, e4b.turn);
        assert_eq!(large.answer_prefix, "<|channel>thought\n<channel|>");
        assert_eq!(Profile::QWEN35.turn, None);
    }
}
