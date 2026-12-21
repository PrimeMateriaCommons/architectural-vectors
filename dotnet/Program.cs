using System.Text.Json;
using Av.Kappa;

var avDir = Path.GetFullPath(Path.Combine(AppContext.BaseDirectory, "../../../.."));
var mdPath = Path.Combine(avDir, "contracts", "ADR-0004-kappa-producer.md");
var kappaPath = Path.Combine(avDir, "kappa", "ADR-0004-kappa-producer.kappa");

var mdRaw = File.ReadAllText(mdPath);
var actualSourceHash = MdCanon.Sha256Prefixed(MdCanon.Canonicalize(mdRaw));
using var doc = JsonDocument.Parse(File.ReadAllText(kappaPath));
var expectedSourceHash = doc.RootElement.GetProperty("source_hash").GetString();

if (actualSourceHash != expectedSourceHash)
{
    Console.Error.WriteLine($"FAIL: source_hash mismatch: {actualSourceHash} != {expectedSourceHash}");
    return 1;
}

// Valid projection + stripped fields
var sampleAv = new Dictionary<string, object?>
{
    ["claim"] = "test",
    ["claim_level"] = "universal",
    ["cone_state"] = "unattempted",
    ["cone"] = Array.Empty<string>(),
    ["method"] = "document",
    ["chain_verdict"] = "NOT_EVALUATED",
    ["claim_kappa"] = "sha256:" + new string('a', 64),
    ["theory_kappa"] = "sha256:" + new string('b', 64),
    ["source_path"] = "ADR-0004-kappa-producer.md",
    ["source_hash"] = actualSourceHash,
    ["signature"] = "strip-me",
    ["signature_status"] = "signed",
    ["signed"] = true,
    ["transmission"] = "local",
    ["holo_hash"] = "sha256:" + new string('c', 64),
};

var projected = ProjectKappa.Project(sampleAv);
if (projected.ContainsKey("signature") || projected.ContainsKey("transmission") || (string?)projected["spec"] != "av/kappa/1")
{
    Console.Error.WriteLine("FAIL: projection did not strip forbidden fields or set spec");
    return 1;
}

// Fail-closed: UNKNOWN_AV_FIELD
try
{
    ProjectKappa.Project(new Dictionary<string, object?> { ["unknown_field"] = 1 });
    Console.Error.WriteLine("FAIL: UNKNOWN_AV_FIELD not rejected");
    return 1;
}
catch (ProjectionException ex) when (ex.Code == "UNKNOWN_AV_FIELD") { }

// Fail-closed: BAD_HASH_FORMAT
try
{
    ProjectKappa.Project(new Dictionary<string, object?> { ["claim_kappa"] = "blake3:" + new string('a', 64) });
    Console.Error.WriteLine("FAIL: BAD_HASH_FORMAT not rejected");
    return 1;
}
catch (ProjectionException ex) when (ex.Code == "BAD_HASH_FORMAT") { }

Console.WriteLine($"DOTNET AV.KAPPA PASS: mdCanon parity ({actualSourceHash}) + projection + 2 fail-closed");
return 0;
