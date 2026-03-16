mod wrapper;

/// Implements IntoLua and FromLua
#[proc_macro_derive(LuaSerde)]
pub fn lua_serde(
	input: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
	wrapper::generate_impls(
		syn::parse_macro_input!(input),
	)
		.unwrap()
		.into()
}
