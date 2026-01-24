# 构建 dApp

## 原理解析

### 核心术语与架构图拆解
在 Solana/Anchor 的世界里，你可以把整个系统想象成一个**“云端自动售货机”**。

#### A. 环境层 (Cluster & Connection)
- Cluster (集群)：就是指 Solana 网络。
    - Localnet: 你的本地电脑（练习场）。
    - Devnet: 官方测试网（不要钱，模拟真实环境）。
    - Mainnet: 真正的钱在流动的网络。
- Connection (连接)：前端与集群通话的“电话线”。它通过 RPC (远程过程调用) 协议发送请求。

#### B. 身份层 (Wallet & Provider)
- Wallet (钱包)：你的私钥。在 Web3 中，没有签名（Signature）任何数据都写不进链。
- Provider (提供者)：这是图中最关键的组件。
    - 它是一个组合体：Provider = Connection + Wallet。
    - 它告诉 Anchor：“我要连接哪个网络，并且由谁来签发这笔交易。”

#### C. 协议层 (IDL - 核心科技)
IDL (Interface Definition Language)：
- 含义：它是连接 Rust（后端）和 TypeScript（前端）的桥梁。
- 原理：Rust 编译后是二进制流，前端看不懂。Anchor 会根据 Rust 代码生成一个 JSON 格式的 IDL 文件，描述了有哪些函数、需要什么参数。
- 就像：你去餐厅吃饭，IDL 就是那份菜单。

#### D. 程序层 (Program)
就是你写的 lib.rs 编译后的二进制文件，部署在链上的一个地址（Program ID）。

### Solana 的核心原理：账户模型 (Account Model)
这是理解 Solana 最难也最重要的一步。

> 核心逻辑：程序（代码）与数据是彻底分离的。

在 Linux 或 Windows 中，.exe 文件执行时可以修改自己的配置文件。但在 Solana 中：

1. Program (代码)：是只读的。它是逻辑，不能改变。
2. Account (数据)：是存储容器。
- 为什么你要 init 一个 message 账户？ 因为你的代码本身存不下推文，它必须在链上申请一块新的“硬盘空间”（账户），把推文写进去。
- 谁付钱？ 就是 payer = author。在链上存东西要付“租金（Rent）”，如果你存的钱足够多，这就是“租金豁免”。

### Anchor 框架到底帮你做了什么？
如果没有 Anchor，原生的 Solana 开发（Native Rust）会让你写代码写到怀疑人生。Anchor 帮你处理了三件最痛苦的事：

**① 账户安全检查 (Security Checks)**
在原生代码中，你需要手动检查：
- 这个账户是不是伪造的？
- 这个签名者是不是本人？
- Anchor 做法：通过 `#[derive(Accounts)]` 里的约束（如 has_one, signer, mut），它在后台自动帮你写好了所有的 if 检查。

**② 序列化与反序列化 (Borsh)**
- 链上：存的是 010101 这种二进制流。
- 前端：需要对象 { topic: "..." }。
- Anchor 做法：自动把 Rust 结构体转成二进制存进去，再自动从二进制解析成 TS 对象返给你。

**③ 指令分发 (Dispatch)**
当你调用 sendMessage 时，Anchor 会自动识别指令标识符（Discriminator），确保调用的就是 pub fn send_message 这个函数，而不是别的。

### 4. 交易执行的生命周期
当你点击 `anchor test` 时，发生了以下闭环：
1. 前端 (TS)：根据 IDL 构造了一个名为 sendMessage 的请求。
2. 签名：Provider 调用钱包对请求签名。
3. 发送：通过 Connection 发给 Cluster (RPC)。
4. 链上 (Rust)：
    - 验证签名和账户合法性。
    - 执行你写的 chars().count() 校验。
    - 修改 message_account 这个“文件”的内容。
5. 返回：交易签名返回给前端。
6. 查询：前端再次请求该账户地址，Anchor 自动把二进制数据翻译成你看到的 JSON。

### 总结
- Solana 是一个高性能的分布式数据库，它的特点是代码和数据分离。
- Anchor 是一个脚手架，它通过 IDL 让你像写传统 Web 接口一样开发区块链。
- 账户 (Account) 是 Solana 的灵魂，一切皆账户。

## 安装依赖
Walk through the installation steps in the [Anchor documentation](https://www.anchor-lang.com/docs/installation).

## 本地部署
如果没有预先配置的网络，尝试部署会导致错误——错误发送请求到 url (http://localhost:8899/)。

所以我们需要先启动本地 Solana 网络。

### 1. 启动本地 Solana 网络
```bash
solana-test-validator
```

### 2. 配置 Solana 客户端

```bash
solana config set --url localhost
```
Solana CLI 默认可能指向的是主网（Mainnet）或测试网（Testnet）。

这条命令告诉你的工具：“别看外面的世界了，盯着我这台电脑上的 8899 端口看。”

### 3. 获取空投
```bash
solana airdrop 1
```
向本地验证节点请求 1 个 SOL。

为什么需要？ 在本地链上，虽然你是“上帝”，但部署合约依然需要支付租金（Rent）和交易费。

没有这 1 个 SOL，你的 anchor deploy 会报错“资金不足”

### 4. 部署合约
```bash
anchor deploy
```

### 5. 重置测试账本
```bash
solana-test-validator --reset
```

### 6. 更新程序 ID
在初始部署过程中，会生成一个新的密钥对，其中包含您的程序识别所必需的公钥地址。

然而，这个公钥地址在部署后并不能立即获取。您可以使用以下 Solana 命令来获取它：
```bash
solana address -k target/deploy/solana_custom-keypair.json
# Example output: 6qg6FnAwoctCJM7PQXGqWHKW6rxFRVv7r4FTGdo3CyJC
```

导航到 `Anchor.toml` 配置文件，并找到 [programs.localnet] 部分。在此部分中更新程序 ID：

```toml
[programs.localnet]
solana_custom = "6qg6FnAwoctCJM7PQXGqWHKW6rxFRVv7r4FTGdo3CyJC"
```

重新构建并部署合约：
```bash
anchor build
anchor deploy
```

### 7. 测试合约
```bash
anchor run test
```
