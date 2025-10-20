import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Amm } from "../target/types/amm";
import { PublicKey } from "@solana/web3.js";

describe("amm", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.amm as Program<Amm>;

  it("Is initialized!", async () => {
    // Add your test here.
    // Note: This test will fail without proper account setup
    // You'll need to provide mint_x, mint_y, and other required accounts
    const tx = await program.methods.initialize(null).rpc();
    console.log("Your transaction signature", tx);
  });
});
