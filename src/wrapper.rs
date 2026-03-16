use proc_macro2::{Span, TokenStream};


pub fn generate_impls(input: TokenStream) -> Result<TokenStream, syn::Error> {
	let name = match syn::parse2(input) {
		Err(e) => return Err(e),
		Ok(syn::Item::Struct(s)) => s.ident,
		Ok(syn::Item::Enum(e)) => e.ident,
		Ok(_) => return Err(syn::Error::new(Span::call_site(), "can only derive on structs and enums")),
	};

	Ok(quote::quote! {
		impl mlua::FromLua for #name {
			fn from_lua(value: mlua::Value, lua: &mlua::Lua) -> mlua::Result<#name> {
				use mlua::LuaSerdeExt;
				lua.from_value(value)
			}
		}

		impl mlua::IntoLua for #name {
			fn into_lua(self, lua: &mlua::Lua) -> mlua::Result<mlua::Value> {
				use mlua::LuaSerdeExt;
				let opts = mlua::SerializeOptions::new()
					.serialize_none_to_null(false)
					.serialize_unit_to_null(false);
				lua.to_value_with(&self, opts)
			}
		}
	})
}
