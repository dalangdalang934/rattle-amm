# Rattle AMM

An offline, fixed-point constant-product AMM library for [Anthropic Rattle](https://github.com/anthropics/rattle). It quotes swaps, computes liquidity shares and exposes reserve-product growth for formal verification with AnTT.

恒定乘积做市池的 8 位定点数参考实现，支持兑换、LP 份额铸造与赎回。原生内核使用 AnTT 契约描述交易前后储备乘积的变化。这里只做离线试算，不提交交易。

## Quick start · 运行

```sh
./amm swap 100 200 10 30
./amm mint 0 0 0 4 9
./amm mint 100 200 50 10 21
./amm burn 100 200 50 5
```

| Command / 参数 | Calculation / 定义 | Output / 结果 |
| --- | --- | --- |
| `swap X Y DX FEE_BPS` | Let A = DX × (10,000 − fee). Output = floor(A × Y / (10,000 × X + A)) in ticks. | 18.13221787 Y, fee 0.03 X, impact 933 bps |
| `mint 0 0 0 DX DY` | First shares = floor(√(DX × DY)) | 6 LP |
| `mint X Y SUPPLY DX DY` | floor(min(DX × supply / X, DY × supply / Y)) | 5 LP |
| `burn X Y SUPPLY SHARES` | Floor each pro-rata withdrawal independently | 10 X, 20 Y |

## Invariant · 储备变化

The input fee stays in the pool: reserves become 110 X and 181.86778213 Y in the first example. Price impact compares actual output with the pre-trade spot quote DX × Y / X, including fees, floored to whole bps. The fee display drops fractional ticks; the quote applies the fee before rounding. The engine rejects a decreasing product and checks for intermediate overflow.

手续费留在池内，兑换后的储备乘积不得下降。后续铸造按比例较小的一侧计份额，超出比例的部分不退款。示例不模拟最低锁定流动性、协议费、转账税或代币重基机制。

Related models: [Uniswap V2 pricing](https://developers.uniswap.org/docs/protocols/v2/concepts/pricing) and [LP accounting](https://github.com/Uniswap/v2-core/blob/6a9e7c97860676e0992f22a49665760444c1cdf5/contracts/UniswapV2Pair.sol#L88-L154). This is a simplified model, not a protocol replica.

## Rattle & AnTT · 构建与契约

Prices and quantities use integer ticks, `SCALE = 100_000_000`; rates use integer basis points, `BPS = 10_000`. The [native kernel](src/invariant.rt) uses `#[total]`, `requires` and `ensures`. [AnTT configuration](proofs/Lib.antt) selects the default proof tactic. These contracts concern the kernel, not the entire financial model.

- `./amm --local test`: Rust 2024 preview (rustc 1.85+, no Cargo). The [preview shim](compat/lib.rs) substitutes the kernel and reuses the domain code. No proof checking.
- `./amm --native test`: use Bazel with the [upstream Rattle toolchain](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source) at `../anthropics-rattle/rattle` on x86-64 Linux with AVX2. Reference: [3237c14](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56).
- 运行 `./amm --help` 查看参数。Linux x86-64 默认原生构建；其他平台默认本地试算。显式指定 `--native` 不会降级为兼容版。

## Interactive Web Counterparts · 在线交互工具

Related browser workflows by [HoldWins Quant Engineering](https://holdwins.com). These references do not imply identical implementation or rounding.

- [Crypto price converter](https://holdwins.com/en/crypto-price/) · [币价换算](https://holdwins.com/crypto-price/)
- [Web3 钱包指南](https://holdwins.com/guides/binance-web3-wallet-web/)

## Status & License · 验证与许可

Only the local rustc preview was tested. Native x86-64 Linux AVX2 Rattle compilation and AnTT proof checking have not been run. Experimental formal-methods reference, not exchange settlement advice.

仅验证了本地兼容版，尚未执行原生 Rattle 构建及 AnTT 证明检查。本项目用于研究，不作为交易所结算依据。

[MIT License](LICENSE) — Copyright (c) 2026 HoldWins Quant Engineering
