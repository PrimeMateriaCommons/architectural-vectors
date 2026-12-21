using System.Text.RegularExpressions;

namespace Av.Kappa;

public sealed class ProjectionException(string code, string message) : Exception($"{code}: {message}")
{
    public string Code { get; } = code;
}

public static partial class ProjectKappa
{
    private static readonly HashSet<string> StrippedFields =
    [
        "signature", "signature_status", "signed", "transmission", "holo_hash"
    ];

    private static readonly HashSet<string> AllowedFields =
    [
        "spec", "claim", "claim_level", "cone_state", "cone", "method",
        "chain_verdict", "claim_kappa", "theory_kappa", "source_path", "source_hash"
    ];

    [GeneratedRegex("^sha256:[0-9a-f]{64}$")]
    private static partial Regex Sha256Regex();

    public static Dictionary<string, object?> Project(IReadOnlyDictionary<string, object?> av)
    {
        var result = new Dictionary<string, object?>(StringComparer.Ordinal)
        {
            ["spec"] = "av/kappa/1"
        };

        foreach (var (key, value) in av)
        {
            if (StrippedFields.Contains(key)) continue;
            if (!AllowedFields.Contains(key))
            {
                throw new ProjectionException("UNKNOWN_AV_FIELD", $"Unknown field: {key}");
            }
            if (key is "claim_kappa" or "theory_kappa" or "source_hash")
            {
                if (value is not string s || !Sha256Regex().IsMatch(s))
                {
                    throw new ProjectionException("BAD_HASH_FORMAT", $"Invalid sha256 format for {key}");
                }
            }
            if (key != "spec")
            {
                result[key] = value;
            }
        }
        return result;
    }
}
