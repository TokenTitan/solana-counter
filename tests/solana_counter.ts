import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { SolanaCounter } from "../target/types/solana_counter";
import { PublicKey, LAMPORTS_PER_SOL } from "@solana/web3.js";
import assert from "assert";

describe("solana_counter", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.SolanaCounter as Program<SolanaCounter>;
  const authority = provider.wallet as anchor.Wallet;

  let counterPda: PublicKey;

  before(async () => {
    // derive the PDA the same way your program does
    [counterPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("counter"), authority.publicKey.toBuffer()],
      program.programId
    );
  });

  it("initializes the counter", async () => {
    await program.methods
      .initialize()
      .accounts({ signer: authority.publicKey })
      .rpc();

    const counter = await program.account.counter.fetch(counterPda);
    assert.equal(counter.count.toNumber(), 0);
    assert.equal(counter.authority.toBytes, authority.publicKey.toBytes) ;
  });

  it("increments the counter", async () => {
    await program.methods
      .increment()
      .accounts({ authority: authority.publicKey })
      .rpc();

    const counter = await program.account.counter.fetch(counterPda);
    assert.equal(counter.count.toNumber(), 1);
  });

  it("donates SOL to the counter", async () => {
    const balanceBefore = await provider.connection.getBalance(counterPda);

    await program.methods
      .donate()
      .accounts({ signer: authority.publicKey })
      .rpc();

    const balanceAfter = await provider.connection.getBalance(counterPda);
    assert.equal(balanceBefore + 10_000_000, balanceAfter);
  });

  it("withdraws SOL from the counter", async () => {
    const balanceBefore = await provider.connection.getBalance(counterPda);

    await program.methods
      .withdraw()
      .accounts({ authority: authority.publicKey })
      .rpc()

    const balanceAfter = await provider.connection.getBalance(counterPda);

    assert.equal(balanceBefore, balanceAfter + 10_000_000);
  });

  it("rejects increment from wrong authority", async () => {
    const attacker = anchor.web3.Keypair.generate();

    await provider.connection.confirmTransaction(
      await provider.connection.requestAirdrop(
        attacker.publicKey,
        1 * anchor.web3.LAMPORTS_PER_SOL
      )
    );

    try {
      await program.methods
        .increment()
        .accounts({
          authority: attacker.publicKey,
          counter: counterPda,
        })
        .signers([attacker])
        .rpc();

      assert.fail("Expected increment to fail");
    } catch (err) {
      assert.ok(
        err.toString().includes("ConstraintSeeds"),
        `Expected ConstraintSeeds error, got: ${err}`
      );
    }
  });
});
