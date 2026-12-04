/* Vala binding for the gcalc-core Rust engine. */
[CCode (cheader_filename = "gcalc_core.h")]
namespace GCalcCore
{
    [CCode (cname = "gcalc_eval")]
    public string? eval (string expression);

    [CCode (cname = "gcalc_last_error")]
    public string? last_error ();

    [CCode (cname = "gcalc_string_free")]
    public void string_free (owned string text);

    [CCode (cname = "gcalc_version")]
    public unowned string version ();
}
