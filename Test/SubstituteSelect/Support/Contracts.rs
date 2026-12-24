use LibraryRest::Substitute;

/// The contracts the registry declares.
pub fn Fn() -> Vec<Substitute::Type::Substitution::Struct> {
	Substitute::Contract::Registry::Registry::Fn()
}
