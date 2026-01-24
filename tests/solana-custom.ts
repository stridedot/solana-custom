import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { SolanaCustom } from "../target/types/solana_custom";
import { assert } from "chai";

describe("solana-custom", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.solanaCustom as Program<SolanaCustom>;

  const message = anchor.web3.Keypair.generate();
  const author = (program.provider as anchor.AnchorProvider).wallet;

  it("Is initialized!", async () => {
    // Add your test here.
    const tx = await program.methods.initialize().rpc();
    console.log("Your transaction signature", tx);
  });


  it('can send a new message', async function () {
    const tx = await program.methods
      .sendMessage('space exploration', 'Discovering new worlds!')
      .accounts({
        message: message.publicKey,
        author: author.publicKey,
      })
      .signers([message])
      .rpc();

    const messageAccount = await program.account.message.fetch(message.publicKey);

    console.log("---------------------------");
    console.log(">>> 成功！messageAccount 内容如下:");
    // 强制转为字符串打印，防止对象被 IDE 吞掉
    console.log(JSON.stringify(messageAccount, null, 2));
    console.log("---------------------------");

    assert.equal(messageAccount.author.toBase58(), program.provider.publicKey.toBase58());
    assert.equal(messageAccount.topic, 'space exploration');
    assert.equal(messageAccount.content, 'Discovering new worlds!');
    assert.ok(messageAccount.timestamp);
  });

  it('can like a message', async () => {
    await program.methods
      .likeMessage()
      .accounts({
        message: message.publicKey,
      })
      .rpc();

    // 重新抓取数据验证
    const messageAccount = await program.account.message.fetch(message.publicKey);
    console.log(">>> 点赞后的数据:", messageAccount.likes.toString());
  });
});
