using System.Security.Cryptography;
using System.Text;

namespace Av.Kappa;

public static class MdCanon
{
    public static string Canonicalize(string rawText)
    {
        if (rawText.Length > 0 && rawText[0] == '\uFEFF')
        {
            rawText = rawText[1..];
        }
        var normalized = rawText.Replace("\r\n", "\n").Replace("\r", "\n");
        var lines = normalized.Split('\n');
        for (int i = 0; i < lines.Length; i++)
        {
            lines[i] = lines[i].TrimEnd(' ', '\t');
        }
        var joined = string.Join('\n', lines).TrimEnd('\n');
        return joined + "\n";
    }

    public static string Sha256Prefixed(string canonicalText)
    {
        var bytes = Encoding.UTF8.GetBytes(canonicalText);
        var hash = SHA256.HashData(bytes);
        return "sha256:" + Convert.ToHexStringLower(hash);
    }
}
