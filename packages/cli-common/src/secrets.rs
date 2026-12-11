//! Secret-owned inputs for (´inv:cli:protected-carriers´).
//! Acquisition and consumers must retain the boundary in
//! (´inv:cli:protected-carriers´); these carriers do not sanitize strings.

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

pub use secrecy::{SecretBox, SecretString};

static NEXT_CATALOGUE: AtomicU64 = AtomicU64::new(1);

/// A checked set of public role names supplied by a caller.
pub struct RoleCatalogue {
    identity: u64,
    names: &'static [&'static str],
}

/// A refusal while checking a role catalogue or a token against one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoleError {
    /// A role name is empty.
    EmptyName,
    /// The same role name occurs twice.
    DuplicateName,
    /// A token belongs to another checked catalogue.
    ForeignCatalogue,
    /// No catalogue identity remains available.
    IdentityExhausted,
}

/// A role token bound to the identity of its checked catalogue.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct RoleId {
    catalogue: u64,
    name: &'static str,
}

impl fmt::Debug for RoleId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name)
    }
}

impl RoleCatalogue {
    /// Check a finite static role set before it can classify a carrier.
    ///
    /// # Errors
    ///
    /// Returns an error for an empty or duplicate name, or if catalogue identities are exhausted.
    /// Justified: Role validation precedes protected-carrier adoption and cannot record itself; `checked_protected_roles` exercises its refusal.
    /// Coverage exception for (´rule:cli:span-coverage´); the role-adoption boundary and that role control cover it.
    pub fn try_new(names: &'static [&'static str]) -> Result<Self, RoleError> {
        for (index, name) in names.iter().enumerate() {
            if name.is_empty() {
                return Err(RoleError::EmptyName);
            }
            if names[..index].contains(name) {
                return Err(RoleError::DuplicateName);
            }
        }
        let identity = NEXT_CATALOGUE
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |value| value.checked_add(1))
            .map_err(|_| RoleError::IdentityExhausted)?;
        Ok(Self { identity, names })
    }

    /// Find a checked token for one of this catalogue's public role names.
    /// Justified: This role lookup is a protected-carrier primitive inside the caller operation; `checked_protected_roles` exercises its result.
    /// Coverage exception for (´rule:cli:span-coverage´); the caller span and that role control cover it.
    #[must_use]
    pub fn role(&self, name: &str) -> Option<RoleId> {
        self.names
            .iter()
            .copied()
            .find(|candidate| *candidate == name)
            .map(|name| RoleId {
                catalogue: self.identity,
                name,
            })
    }

    /// Check that a token came from this catalogue.
    ///
    /// # Errors
    ///
    /// Returns an error when the token belongs to another checked catalogue.
    /// Justified: This identity check is a protected-carrier primitive inside the caller operation; `checked_protected_roles` exercises its refusal.
    /// Coverage exception for (´rule:cli:span-coverage´); the caller span and that role control cover it.
    pub fn check(&self, role: RoleId) -> Result<(), RoleError> {
        if role.catalogue == self.identity {
            Ok(())
        } else {
            Err(RoleError::ForeignCatalogue)
        }
    }
}

/// A role-labelled, secret-owned string with neither Display nor Serialize.
pub struct PrivateString {
    role: RoleId,
    value: SecretString,
}

impl PrivateString {
    /// Adopt storage that was already secret-typed at acquisition, using a token from the selected catalogue.
    ///
    /// # Errors
    ///
    /// Returns a foreign-catalogue error with the protected carrier unchanged when the token belongs elsewhere.
    /// Justified: Protected-carrier adoption remains within its caller operation and must not recursively observe the secret; `checked_protected_roles` exercises its foreign-role refusal.
    /// Coverage exception for (´rule:cli:span-coverage´); the caller span and that role control cover it.
    pub fn new(catalogue: &RoleCatalogue, role: RoleId, value: SecretString) -> Result<Self, (RoleError, SecretString)> {
        if let Err(error) = catalogue.check(role) {
            return Err((error, value));
        }
        Ok(Self { role, value })
    }

    /// Borrow the protected carrier, without exposing its contents.
    #[must_use]
    /// Justified: Const evaluation cannot emit runtime events; the caller operation accounts its execution without changing this compile-time contract.
    /// Coverage exception for (´rule:cli:span-coverage´); the enclosing caller's declared span and the focused test exercising that operation cover this item.
    pub const fn secret(&self) -> &SecretString {
        &self.value
    }
}

impl fmt::Debug for PrivateString {
    /// Justified: This observation or protected-carrier primitive executes inside the explicit operation and delivery machinery; instrumenting it recursively would make observation observe itself.
    /// Coverage exception for (´rule:cli:span-coverage´); the enclosing caller's declared span and the focused test exercising that operation cover this item.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "PrivateString {{ role: {:?}, value: [REDACTED] }}", self.role)
    }
}

/// Secret-owned bytes, including whole zeroizing private input buffers.
pub struct PrivateBytes {
    role: RoleId,
    value: SecretBox<[u8]>,
}

impl PrivateBytes {
    /// Adopt an already protected input buffer, never an ordinary observation value.
    ///
    /// # Errors
    ///
    /// Returns a foreign-catalogue error with the protected carrier unchanged when the token belongs elsewhere.
    /// Justified: Protected-carrier adoption remains within its caller operation and must not recursively observe the secret; `checked_protected_roles` exercises its foreign-role refusal.
    /// Coverage exception for (´rule:cli:span-coverage´); the caller span and that role control cover it.
    pub fn new(catalogue: &RoleCatalogue, role: RoleId, value: SecretBox<[u8]>) -> Result<Self, (RoleError, SecretBox<[u8]>)> {
        if let Err(error) = catalogue.check(role) {
            return Err((error, value));
        }
        Ok(Self { role, value })
    }

    /// Borrow the protected carrier; explicit exposure consumers require admission.
    #[must_use]
    /// Justified: Const evaluation cannot emit runtime events; the caller operation accounts its execution without changing this compile-time contract.
    /// Coverage exception for (´rule:cli:span-coverage´); the enclosing caller's declared span and the focused test exercising that operation cover this item.
    pub const fn secret(&self) -> &SecretBox<[u8]> {
        &self.value
    }
}

impl fmt::Debug for PrivateBytes {
    /// Justified: This observation or protected-carrier primitive executes inside the explicit operation and delivery machinery; instrumenting it recursively would make observation observe itself.
    /// Coverage exception for (´rule:cli:span-coverage´); the enclosing caller's declared span and the focused test exercising that operation cover this item.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "PrivateBytes {{ role: {:?}, value: [REDACTED] }}", self.role)
    }
}
