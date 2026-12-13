//! Reviewed 1.01 image and script bindings. Never execute the image.
use super::*;
use crate::mes::{ChoiceIndex, Module};
pub const PROFILE: &str = "fuyukuru-101";
pub const JAPANESE: &str = "fuyukuru_日文修复.exe";
pub const RETAIL: &str = "fuyukuru.exe";
pub const UPDATE: &str = "官方修正补丁备份/image/script.arc";
const JP: &str = "8ee70a1da42737ea4b15bccd4491d1c2a9ca9b2d2079533c9e7a8c66f3f715c2";
const V101: &str = "b5b163ceb979d9825c6586401da005d51a57f4005a93cf227ca304bf9e831988";
const V100: &str = "9797a7cb71955c0ddb4b4865e0e592166f82386a5e642bd25072922cf9d6d9fa";
const ORIGINAL: &str = "a0674244c970697e7e278b9aa52861e8ca93a7fe8fcc1675678876e8b2624174";
pub const PATCH: &str = "1cacd8ed2ff64ead155d6a424905d6b9d3b85019668df31d598488d574a07644";
pub const ATLAS: &str = "silky/layer/TITLE_P.AKB";
pub const ATLAS_SIZE: [u32; 2] = [1700, 720];

pub fn matches_name(name: &str) -> bool {
    [JAPANESE, RETAIL]
        .iter()
        .any(|n| name.eq_ignore_ascii_case(n))
}

pub fn verify(name: &str, bytes: &[u8]) -> Result<()> {
    let hash = format!("{:x}", Sha256::digest(bytes));
    ensure!(
        hash != V100,
        "unsupported Fuyukuru 1.00 executable, select the reviewed 1.01 installation"
    );
    ensure!(
        (name.eq_ignore_ascii_case(JAPANESE) && hash == JP)
            || (name.eq_ignore_ascii_case(RETAIL) && hash == V101),
        "unreviewed Fuyukuru executable"
    );
    Ok(())
}

/// The official update replaces the entire script archive. Do not union
/// members from different versions or search recursively for backups.
pub fn needs_update(bytes: &[u8]) -> Result<bool> {
    let hash = format!("{:x}", Sha256::digest(bytes));
    ensure!(
        hash == ORIGINAL || hash == PATCH,
        "unreviewed Fuyukuru script archive"
    );
    Ok(hash == ORIGINAL)
}

pub(crate) fn title(storage: &dyn ClientStorage, name: &str) -> Result<Vec<Button>> {
    let bytes = read(storage, name, 8 << 20)?;
    verify(name, &bytes)?;
    let pe = PeData::parse(&bytes)?;
    ensure!(
        dimensions(storage, ATLAS)? == ATLAS_SIZE,
        "unexpected Fuyukuru atlas"
    );
    let mut result = buttons(
        &read(storage, "silky/data/TITLE.AREA", 4096)?,
        pe.rva_slice(0x158da0, 8 * BUTTONS)?,
        pe.rva_slice(0x158e40, 8 * BUTTONS)?,
        ATLAS_SIZE,
    )?;
    result.extend(button_group(
        &read(storage, "silky/data/TITLE2.AREA", 4096)?,
        pe.rva_slice(0x158dd0, 32)?,
        pe.rva_slice(0x158e70, 32)?,
        ATLAS_SIZE,
        256,
        4,
    )?);
    Ok(result)
}

pub(crate) const MODULES: [(&str, &str); 5] = [
    (
        "START.MES",
        "f9fa0048b15803353144c96adc3f7ae3f53b4102802a478af6605a01618fe076",
    ),
    (
        "MAIN.MES",
        "0d56903e5e1cbbb2442a7a12ed74c82d5410bf96ef540634ef75df7c6ccd3b32",
    ),
    (
        "LIBLARY.LIB",
        "9745e6b3a59a12be99ee6b7fe76228f83f73153477d10c71e587d52000a8067b",
    ),
    (
        "FK001.MES",
        "8a6610ff47b96f5b062dfbdf22ab259be7ff43e3ca5cf60279ee9b10b4b9ed8b",
    ),
    (
        "FK002.MES",
        "259ae7eb5524406b5d6a173b968bf761903ce83f03f69cf5e2dae57bc0b410ac",
    ),
];

pub(crate) fn module(name: &str, bytes: Vec<u8>) -> Result<Module> {
    let (_, digest) = MODULES
        .iter()
        .find(|(n, _)| name == *n)
        .context("unreviewed scenario")?;
    verify_bytes(&bytes, digest, name)?;
    Module::checked(name, bytes, ChoiceIndex::PrimaryLabel)
}
