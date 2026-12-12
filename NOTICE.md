# Attribution

The new code in this repository is licensed under [MIT](LICENSE). Existing works and external dependencies retain their own notices and terms.

Nervina DEX is the work of Nervina Labs, including dylan, Dylan Duan, cipher wang and zhangyaning. See [the reference tree](https://github.com/nervina-labs/ckb-dex-contract/tree/87ad26c74958bbc95d458df9133cdc32bfcd386d) and the [author history](https://github.com/nervina-labs/ckb-dex-contract/commits/87ad26c74958bbc95d458df9133cdc32bfcd386d). No repository-wide license found at this pin.

The test harness imports the pinned compiler's measurement and memory observer code under the [CellScript Core Team MIT notice](licenses/CellScript-MIT). The experiment does not redistribute the upstream contract source or binaries.

Rust dex-lock and sudt are separate binaries. The currency branch also relies on an external token Type script. No original code is vendored.

The [CKB Rust SDK](https://github.com/nervosnetwork/ckb-sdk-rust/tree/1fbf3d4c9b35ef90bdb9e6621a8d26edde6325ce) test binary is fetched from its original repository. See the [MIT notice](https://github.com/nervosnetwork/ckb-sdk-rust/blob/1fbf3d4c9b35ef90bdb9e6621a8d26edde6325ce/LICENSE), copyright 2018 Nervos Foundation. The signed asset experiment stores hashes and transactions with the binary data removed.
