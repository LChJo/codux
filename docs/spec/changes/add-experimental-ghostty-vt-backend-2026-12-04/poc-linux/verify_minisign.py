#!/usr/bin/env python3
"""Verify a minisign signature using only python3 stdlib + openssl (Ed25519).

minisign is not installed in the guest; this reproduces its verification:
  pubkey  = base64("Ed" || keyid[8] || ed25519_pk[32])
  .minisig = untrusted comment / base64(algo[2] || keyid[8] || sig[64])
             / trusted comment / base64(global_sig[64])
  algo "Ed": Ed25519 over the file bytes (legacy)
  algo "ED": Ed25519 over Blake2b-512(file) (prehashed; trusted comment "hashed")
  global_sig covers (sig[64] || trusted_comment_bytes), hashed the same way.
Exit 0 = verified, 1 = failure (reason on stderr).
"""
import base64, hashlib, subprocess, sys, tempfile, os

def main():
    pub_b64, sig_path, msg_path = sys.argv[1], sys.argv[2], sys.argv[3]
    raw = base64.b64decode(pub_b64)
    assert raw[:2] == b"Ed" and len(raw) == 42, "bad pubkey format"
    keyid, pk = raw[2:10], raw[10:42]
    lines = open(sig_path, "rb").read().splitlines()
    assert lines[0].startswith(b"untrusted comment:"), "bad minisig header"
    sigblob = base64.b64decode(lines[1])
    assert sigblob[:2] in (b"Ed", b"ED") and len(sigblob) == 74, "bad signature blob"
    algo = sigblob[:2]
    assert sigblob[2:10] == keyid, "keyid mismatch"
    sig = sigblob[10:74]
    assert lines[2].startswith(b"trusted comment:"), "bad trusted comment"
    trusted = lines[2].split(b":", 1)[1].lstrip(b" ")
    global_sig = base64.b64decode(lines[3])
    msg = open(msg_path, "rb").read()
    if algo == b"ED":
        msg = hashlib.blake2b(msg, digest_size=64).digest()
    # minisign verify(): global sig covers raw sig||trusted_comment even when
    # the file signature is prehashed (jedisct1/minisign src/minisign.c).
    global_msg = sig + trusted

    # DER SubjectPublicKeyInfo for Ed25519 (OID 1.3.101.112)
    der = bytes.fromhex("302a300506032b6570032100") + pk
    with tempfile.TemporaryDirectory() as td:
        pkf = os.path.join(td, "pub.der"); open(pkf, "wb").write(der)
        def verify(data, signature, label):
            mf = os.path.join(td, "msg"); open(mf, "wb").write(data)
            sf = os.path.join(td, "sig"); open(sf, "wb").write(signature)
            r = subprocess.run(
                ["openssl", "pkeyutl", "-verify", "-pubin", "-inkey", pkf,
                 "-keyform", "DER", "-rawin", "-in", mf, "-sigfile", sf],
                capture_output=True, text=True)
            print(f"{label}: {r.stdout.strip() or r.stderr.strip()}")
            return r.returncode == 0
        ok1 = verify(msg, sig, "file signature")
        ok2 = verify(global_msg, global_sig, "trusted-comment signature")
    if ok1 and ok2:
        print("MINISIGN VERIFIED (openssl Ed25519, official ghostty public key)")
        return 0
    print("MINISIGN VERIFICATION FAILED", file=sys.stderr)
    return 1

if __name__ == "__main__":
    sys.exit(main())
