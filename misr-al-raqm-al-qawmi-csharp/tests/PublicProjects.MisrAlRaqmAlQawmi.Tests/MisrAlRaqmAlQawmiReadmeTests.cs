// The README's code examples, run as tests so that the README cannot drift from the code.
// Generated from the same snippets as the README.
using System.Linq;
using Xunit;

namespace PublicProjects.Tests;

public class MisrAlRaqmAlQawmiReadmeTests
{
    /// <summary>README: 1. Validate what the user typed</summary>
    [Fact]
    public void Tutorial1()
    {
        var typed = "29001011234567";
        if (MisrAlRaqmAlQawmi.Validate(typed) is null)
        {
            // Accept the value.
        }
        Assert.True(MisrAlRaqmAlQawmi.IsValid(typed));
    }

    /// <summary>README: 2. Tell the user what is wrong</summary>
    [Fact]
    public void Tutorial2()
    {
        static string Message(MisrAlRaqmAlQawmiError error) => error switch
        {
                MisrAlRaqmAlQawmiError.Characters => "This number contains characters that are not allowed.",
                MisrAlRaqmAlQawmiError.Length => "This number has the wrong number of characters.",
                MisrAlRaqmAlQawmiError.Checksum => "This number looks mistyped: its check digit does not match.",
                MisrAlRaqmAlQawmiError.Date => "The date of birth in this number is not a real date.",
                MisrAlRaqmAlQawmiError.Structure => "This number does not follow the issuing rules.",
            _ => "This number is not valid.",
        };

        var error = MisrAlRaqmAlQawmi.Validate("\u00a79001011234567");
        Assert.Equal("This number contains characters that are not allowed.", error is { } e ? Message(e) : "");
    }

    /// <summary>README: 3. Keep the validated value</summary>
    [Fact]
    public void Tutorial3()
    {
        static string Record(MisrAlRaqmAlQawmi id) => $"stored {id.Value.Length} characters";

        var id = MisrAlRaqmAlQawmi.Parse("29001011234567");
        Assert.Equal("29001011234567", id.Value);
        Assert.Equal("stored 14 characters", Record(id));
    }

    /// <summary>README: 4. Normalize before storing</summary>
    [Fact]
    public void Tutorial4()
    {
        Assert.Equal("29001011234567", MisrAlRaqmAlQawmi.Compact("29001011234567"));
    }

    /// <summary>README: 5. Check many values at once</summary>
    [Fact]
    public void Tutorial5()
    {
        string[] inputs = ["29001011234567", "\u00a79001011234567", ""];
        var accepted = inputs.Where(MisrAlRaqmAlQawmi.IsValid).ToArray();
        Assert.Equal(new[] { "29001011234567" }, accepted);

        var problems = inputs.Select(MisrAlRaqmAlQawmi.Validate).Where(error => error is not null).ToArray();
        Assert.Equal(2, problems.Length);
    }

    /// <summary>README: 6. Catch an invalid value</summary>
    [Fact]
    public void Tutorial6()
    {
        var thrown = Assert.Throws<MisrAlRaqmAlQawmiException>(() => MisrAlRaqmAlQawmi.Parse("\u00a79001011234567"));
        Assert.Equal(MisrAlRaqmAlQawmiError.Characters, thrown.Error);
        Assert.False(MisrAlRaqmAlQawmi.TryParse("\u00a79001011234567", out _));
    }
}
