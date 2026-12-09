
#[tokio::main]
pub async fn main() -> Result<(), Box<dyn std::error::Error>> {

woosh::__internal::prose("LS0tCnRpdGxlOiAid29vc2ggdGVzdCBkb2N1bWVudCIKanVweXRlcjoKICBqdXB5dGV4dDoKICAgIHRleHRfcmVwcmVzZW50YXRpb246CiAgICAgIGV4dGVuc2lvbjogLm1kCiAgICAgIGZvcm1hdF9uYW1lOiBtYXJrZG93bgogIGtlcm5lbHNwZWM6CiAgICBkaXNwbGF5X25hbWU6IFJ1c3QKICAgIGxhbmd1YWdlOiBydXN0CiAgICBuYW1lOiBydXN0Cndvb3NoOgogIGVycm9yX3R5cGU6ICJCb3g8ZHluIHN0ZDo6ZXJyb3I6OkVycm9yPiIKICBydW50aW1lOiBUb2tpbwotLS0KCkV4ZXJjaXNlcyB0aGUgaGFwcHkgcGF0aDogcHJvc2UsIGNlbGxzLCBzaGFyZWQgc2NvcGUsIG91dHB1dCBmb3JtYXRzLgpFdmVyeSBjZWxsIGJlbG93IHJ1bnMgaW5zaWRlIG9uZSBnZW5lcmF0ZWQgYG1haW5gLgoKIyMgUGxhaW4gc3Rkb3V0IGFuZCBzaGFyZWQgdmFyaWFibGVzCgo=");


woosh::__internal::start_cell("bGV0IHggPSAyMTsKcHJpbnRsbiEoInggPSB7eH0iKTsK");
let x = 21;
println!("x = {x}");

woosh::__internal::end_cell();


woosh::__internal::prose("CgpUaGUgbmV4dCBjZWxsIHJldXNlcyBgeGAgZnJvbSB0aGUgb25lIGFib3ZlLCBiZWNhdXNlIGFsbCBjZWxscyBzaGFyZSBhIHNjb3BlLgpJdCBhbHNvIHByaW50cyB3aXRob3V0IGEgdHJhaWxpbmcgbmV3bGluZSwgd2hpY2ggbXVzdCBub3Qgc3dhbGxvdyB0aGUgbWFya2VyCnRoYXQgZm9sbG93cy4KCg==");


woosh::__internal::start_cell("bGV0IGRvdWJsZWQgPSB4ICogMjsKcHJpbnQhKCJkb3VibGVkID0ge2RvdWJsZWR9Iik7Cg==");
let doubled = x * 2;
print!("doubled = {doubled}");

woosh::__internal::end_cell();


woosh::__internal::prose("CgojIyBJdGVtcyBhbmQgc3RhdGVtZW50cyBtaXhlZCB0b2dldGhlcgoK");


woosh::__internal::start_cell("dXNlIHN0ZDo6Zm10OwoKc3RydWN0IFBvaW50IHsgeDogZjY0LCB5OiBmNjQgfQoKaW1wbCBmbXQ6OkRpc3BsYXkgZm9yIFBvaW50IHsKICAgIGZuIGZtdCgmc2VsZiwgZjogJm11dCBmbXQ6OkZvcm1hdHRlcikgLT4gZm10OjpSZXN1bHQgewogICAgICAgIHdyaXRlIShmLCAiKHs6LjF9LCB7Oi4xfSkiLCBzZWxmLngsIHNlbGYueSkKICAgIH0KfQoKZm4gbm9ybShwOiAmUG9pbnQpIC0+IGY2NCB7IHAueC5oeXBvdChwLnkpIH0KCmxldCBwID0gUG9pbnQgeyB4OiAzLjAsIHk6IDQuMCB9OwpwcmludGxuISgie3B9IGhhcyBub3JtIHt9Iiwgbm9ybSgmcCkpOwo=");
use std::fmt;

struct Point { x: f64, y: f64 }

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({:.1}, {:.1})", self.x, self.y)
    }
}

fn norm(p: &Point) -> f64 { p.x.hypot(p.y) }

let p = Point { x: 3.0, y: 4.0 };
println!("{p} has norm {}", norm(&p));

woosh::__internal::end_cell();


woosh::__internal::prose("CgojIyBTdGRlcnIKClRoaXMgY2VsbCB3cml0ZXMgdG8gYm90aCBzdHJlYW1zLCBzbyBlYWNoIHNob3VsZCBsYW5kIHVuZGVyIHRoZSByaWdodCBsYWJlbC4KCg==");


woosh::__internal::start_cell("cHJpbnRsbiEoInRvIHN0ZG91dCIpOwplcHJpbnRsbiEoInRvIHN0ZGVyciIpOwo=");
println!("to stdout");
eprintln!("to stderr");

woosh::__internal::end_cell();


woosh::__internal::prose("CgojIyBFcnJvciBwcm9wYWdhdGlvbiB3aXRoIGA/YAoK");


woosh::__internal::start_cell("bGV0IG46IGkzMiA9ICI0MiIucGFyc2UoKT87CnByaW50bG4hKCJwYXJzZWQge259Iik7Cg==");
let n: i32 = "42".parse()?;
println!("parsed {n}");

woosh::__internal::end_cell();


woosh::__internal::prose("CgojIyBBIGNlbGwgd2l0aCBubyBvdXRwdXQKClRoaXMgb25lIHNob3VsZCBwcm9kdWNlIG5vIG91dHB1dCBibG9jayBhdCBhbGwuCgo=");


woosh::__internal::start_cell("bGV0IF9xdWlldCA9IDEgKyAxOwo=");
let _quiet = 1 + 1;

woosh::__internal::end_cell();


woosh::__internal::prose("CgojIyBSaWNoIG91dHB1dCBmb3JtYXRzCgpNYXJrZG93biwgcGFzdGVkIGludG8gdGhlIHBhZ2UgKHRhYmxlIG5lZWRzIGJsYW5rIGxpbmVzIGFyb3VuZCBpdCk6Cgo=");


woosh::__internal::start_cell("dXNlIHdvb3NoOjp3b29zaF9tYXJrZG93bjsKCndvb3NoX21hcmtkb3duKCJcbnwgbiB8IG4gc3F1YXJlZCB8XG58LS0tfC0tLXxcbnwgMiB8IDQgfFxufCAzIHwgOSB8XG5cbiIpOwo=");
use woosh::woosh_markdown;

woosh_markdown("\n| n | n squared |\n|---|---|\n| 2 | 4 |\n| 3 | 9 |\n\n");

woosh::__internal::end_cell();


woosh::__internal::prose("CgpIVE1MLCBhcyBhIHJhdyBibG9jazoKCg==");


woosh::__internal::start_cell("dXNlIHdvb3NoOjp3b29zaF9odG1sOwoKd29vc2hfaHRtbChyIyI8ZGl2IHN0eWxlPSJwYWRkaW5nOjhweDtib3JkZXI6MXB4IHNvbGlkICM4ODgiPnJhdyA8Yj5IVE1MPC9iPjwvZGl2PiIjKTsK");
use woosh::woosh_html;

woosh_html(r#"<div style="padding:8px;border:1px solid #888">raw <b>HTML</b></div>"#);

woosh::__internal::end_cell();


woosh::__internal::prose("CgpTVkc6Cgo=");


woosh::__internal::start_cell("dXNlIHdvb3NoOjp3b29zaF9zdmc7Cgp3b29zaF9zdmcociMjIjxzdmcgeG1sbnM9Imh0dHA6Ly93d3cudzMub3JnLzIwMDAvc3ZnIiB3aWR0aD0iODAiIGhlaWdodD0iODAiPgogIDxjaXJjbGUgY3g9IjQwIiBjeT0iNDAiIHI9IjMwIiBmaWxsPSIjNGE5MGQ5Ii8+Cjwvc3ZnPiIjIyk7Cg==");
use woosh::woosh_svg;

woosh_svg(r##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="80">
  <circle cx="40" cy="40" r="30" fill="#4a90d9"/>
</svg>"##);

woosh::__internal::end_cell();


woosh::__internal::prose("CgpUZXh0IG91dHB1dCBmb2xsb3dlZCBieSBhIGZvcm1hdCBibG9jayBpbiB0aGUgc2FtZSBjZWxsOgoK");


woosh::__internal::start_cell("cHJpbnRsbiEoImJlZm9yZSB0aGUgaHRtbCIpOwp3b29zaDo6d29vc2hfaHRtbCgiPGk+aW5zaWRlPC9pPiIpOwpwcmludGxuISgiYWZ0ZXIgdGhlIGh0bWwiKTsK");
println!("before the html");
woosh::woosh_html("<i>inside</i>");
println!("after the html");

woosh::__internal::end_cell();


woosh::__internal::prose("CgojIyBGZW5jZSBlZGdlIGNhc2VzCgpBIG5vbi1SdXN0IGJsb2NrIG11c3Qgc3RheSBpbiB0aGUgcHJvc2UgYW5kIG5ldmVyIGJlIGV4ZWN1dGVkOgoKYGBgcHl0aG9uCnByaW50KCJ0aGlzIGlzIG5vdCBydW4iKQpgYGAKCkEgbG9uZ2VyIGZlbmNlIGNvbnRhaW5pbmcgYSBzaG9ydGVyIG9uZS4gVGhlIGNlbGwgcHJpbnRzIHRyaXBsZSBiYWNrdGlja3MsIHNvCnRoZSB3b3ZlbiBvdXRwdXQgZmVuY2UgaGFzIHRvIGJlIGxvbmdlciB0aGFuIHRocmVlIG9yIGl0IHdpbGwgYnJlYWsgdGhlIHBhZ2U6Cgo=");


woosh::__internal::start_cell("cHJpbnRsbiEoImBgYCIpOwpwcmludGxuISgibm90IGEgcmVhbCBmZW5jZSIpOwpwcmludGxuISgiYGBgIik7Cg==");
println!("```");
println!("not a real fence");
println!("```");

woosh::__internal::end_cell();


woosh::__internal::prose("CgpVbmljb2RlIHN1cnZpdmVzIHRoZSByb3VuZCB0cmlwOgoK");


woosh::__internal::start_cell("cHJpbnRsbiEoImjDqWxsbyB3w7ZybGQsIOadseS6rCwg8J+mgCIpOwo=");
println!("héllo wörld, 東京, 🦀");

woosh::__internal::end_cell();


woosh::__internal::prose("CgojIyBMYXN0IGNlbGwKCklmIHRoZSBydW4gZmluaXNoZWQsIHRoZSBgRE9ORWAgbWFya2VyIGFycml2ZWQgYWZ0ZXIgdGhpcyBvbmUuCgo=");


woosh::__internal::start_cell("cHJpbnRsbiEoImRvbmUiKTsK");
println!("done");

woosh::__internal::end_cell();


woosh::__internal::finish();

Ok(())
}
