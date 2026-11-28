use std::{
    hint::black_box,
    time::{Duration, Instant},
};

use bip39::{Language, Mnemonic};
use pbkdf2::pbkdf2_hmac;
use rayon::prelude::*;
use rustovan::{
    derivation::{derive_bip39_seed, derive_ton_private_key_from_seed},
    wallet::{Network, WalletVersion, derive_friendly_address_bytes},
};
use sha2::Sha512;
use zeroize::Zeroizing;

const CORPUS_SIZE: usize = 256;

fn usage() -> ! {
    eprintln!(
        "usage: cargo bench --bench cpu_pipeline -- [--phase all|core|pbkdf2|wallet|full] [--wallet v4r2|all] [--threads N] [--seconds N]"
    );
    std::process::exit(2);
}

fn arguments() -> (String, Vec<WalletVersion>, usize, Duration) {
    let mut phase = "all".to_owned();
    let mut wallet_arg = None;
    let mut threads = std::thread::available_parallelism().map_or(1, usize::from);
    let mut seconds = 3u64;
    let mut args = std::env::args().skip(1).filter(|arg| arg != "--bench");
    while let Some(arg) = args.next() {
        let value = args.next().unwrap_or_else(|| usage());
        match arg.as_str() {
            "--phase" => phase = value,
            "--wallet" => wallet_arg = Some(value),
            "--threads" => {
                threads = value
                    .parse()
                    .ok()
                    .filter(|n| *n > 0)
                    .unwrap_or_else(|| usage())
            }
            "--seconds" => {
                seconds = value
                    .parse()
                    .ok()
                    .filter(|n| *n > 0)
                    .unwrap_or_else(|| usage())
            }
            _ => usage(),
        }
    }
    if !matches!(
        phase.as_str(),
        "all" | "core" | "pbkdf2" | "wallet" | "full"
    ) {
        usage();
    }
    let wallets = match wallet_arg.as_deref() {
        Some("all") => WalletVersion::ALL.to_vec(),
        Some(name) => vec![WalletVersion::parse(name).unwrap_or_else(|_| usage())],
        None => vec![WalletVersion::V4R2],
    };
    (phase, wallets, threads, Duration::from_secs(seconds))
}

fn deterministic_mnemonic(index: usize) -> Mnemonic {
    // Public, deterministic benchmark corpus. These are not user wallets and
    // are never printed; unique entropy avoids measuring a cached single input.
    let mut state = (index as u64).wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut entropy = [0u8; 16];
    for byte in &mut entropy {
        state ^= state >> 30;
        state = state.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        state ^= state >> 27;
        state = state.wrapping_mul(0x94d0_49bb_1331_11eb);
        state ^= state >> 31;
        *byte = state as u8;
    }
    Mnemonic::from_entropy_in(Language::English, &entropy).expect("valid 128-bit entropy")
}

fn make_corpus() -> Vec<Mnemonic> {
    (0..CORPUS_SIZE).map(deterministic_mnemonic).collect()
}

fn pbkdf2_core(phrase: &[u8]) -> Zeroizing<[u8; 64]> {
    let mut seed = Zeroizing::new([0u8; 64]);
    pbkdf2_hmac::<Sha512>(phrase, b"mnemonic", 2048, &mut seed[..]);
    seed
}

fn derive_address(wallet: WalletVersion, mnemonic: &Mnemonic) -> [u8; 48] {
    let seed = derive_bip39_seed(mnemonic, "");
    let private_key = derive_ton_private_key_from_seed(&seed, 0).expect("account zero is valid");
    derive_friendly_address_bytes(wallet, &private_key, Network::Mainnet, 0, 0, true)
        .expect("wallet address derivation succeeds")
}

fn report_rate(label: &str, seconds: Duration, mut operation: impl FnMut(usize)) {
    let warmup_until = Instant::now() + Duration::from_secs(1);
    let mut index = 0usize;
    while Instant::now() < warmup_until {
        operation(index);
        index = index.wrapping_add(1);
    }

    let started = Instant::now();
    index = 0;
    loop {
        operation(index);
        index = index.wrapping_add(1);
        if index.is_multiple_of(64) && started.elapsed() >= seconds {
            break;
        }
    }
    let elapsed = started.elapsed().as_secs_f64();
    println!(
        "phase={label} candidates={} elapsed_s={elapsed:.3} rate={:.2}/s",
        index,
        index as f64 / elapsed
    );
}

fn report_full_rate(wallet: WalletVersion, threads: usize, seconds: Duration, corpus: &[Mnemonic]) {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .expect("benchmark worker pool builds");
    let warmup_until = Instant::now() + Duration::from_secs(2);
    pool.install(|| {
        (0..threads).into_par_iter().for_each(|worker| {
            let mut index = worker;
            while Instant::now() < warmup_until {
                black_box(derive_address(wallet, &corpus[index % corpus.len()]));
                index = index.wrapping_add(threads);
            }
        });
    });

    let started = Instant::now();
    let counts: Vec<u64> = pool.install(|| {
        (0..threads)
            .into_par_iter()
            .map(|worker| {
                let mut index = worker;
                let mut count = 0u64;
                loop {
                    black_box(derive_address(wallet, &corpus[index % corpus.len()]));
                    index = index.wrapping_add(threads);
                    count += 1;
                    if count.is_multiple_of(64) && started.elapsed() >= seconds {
                        break;
                    }
                }
                count
            })
            .collect()
    });
    let elapsed = started.elapsed().as_secs_f64();
    let count: u64 = counts.iter().sum();
    println!(
        "phase=full wallet={} threads={} candidates={} elapsed_s={elapsed:.3} rate={:.2}/s",
        wallet.name(),
        threads,
        count,
        count as f64 / elapsed
    );
}

fn main() {
    let (phase, wallets, threads, seconds) = arguments();
    let corpus = make_corpus();
    let seeds: Vec<_> = corpus
        .iter()
        .map(|mnemonic| derive_bip39_seed(mnemonic, ""))
        .collect();

    let public_phrase = corpus[0].to_string();
    if phase == "all" || phase == "core" {
        report_rate("pbkdf2_core_rustcrypto", seconds, |_| {
            black_box(pbkdf2_core(public_phrase.as_bytes()));
        });
    }
    if phase == "all" || phase == "pbkdf2" {
        report_rate("bip39_seed", seconds, |index| {
            black_box(derive_bip39_seed(&corpus[index % corpus.len()], ""));
        });
    }
    for wallet in wallets {
        println!(
            "benchmark=cpu_pipeline wallet={} corpus={} passphrase=empty output=aggregate_only",
            wallet.name(),
            corpus.len()
        );
        if phase == "all" || phase == "wallet" {
            report_rate("wallet_from_seed", seconds, |index| {
                let private_key = derive_ton_private_key_from_seed(&seeds[index % seeds.len()], 0)
                    .expect("account zero is valid");
                black_box(
                    derive_friendly_address_bytes(
                        wallet,
                        &private_key,
                        Network::Mainnet,
                        0,
                        0,
                        true,
                    )
                    .expect("wallet address derivation succeeds"),
                );
            });
        }
        if phase == "all" || phase == "full" {
            report_full_rate(wallet, threads, seconds, &corpus);
        }
    }
}
