//! Lab career extension. Only the successful replacement of the complete career
//! file commits an order. No model lookup, external sidecar, or tuning override.
use super::{Garage, OwnedCar, careers, file, shop::Shop};
use cardb::wheels::PRICE;
use engine_storage::Store;
use std::{path::Path, time::Duration};

pub fn valid(s: &str) -> bool {
    let fields: Vec<_> = s.split('/').collect();
    fields.len() == 5
        && fields[0] == "w1"
        && matches!(fields[1], "2" | "3" | "4")
        && matches!(fields[2], "0" | "1" | "2")
        && fields[3].len() == 64
        && fields[3].bytes().all(|b| b.is_ascii_hexdigit())
        && (1..=180).contains(&fields[4].len())
        && fields[4]
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.~".contains(&b))
}

impl OwnedCar {
    pub fn visual_wheel(&self) -> Option<u32> {
        match &self.wheel_design {
            Some(key) => draw::rims::lookup(key),
            None => self.wheel(),
        }
    }
}
impl Garage {
    pub fn assign_wheel_ids(&mut self) {
        if self.wheel_profile == [0; 16] {
            return;
        }
        for c in &mut self.cars {
            if c.wheel_uid == 0
                && let Some(next) = self.wheel_last.checked_add(1)
            {
                self.wheel_last = next;
                c.wheel_uid = next;
            }
        }
    }
    fn wheel_order(&mut self, shop: &Shop, car: usize, token: u32) -> Result<i64, String> {
        let c = self.cars.get(car).ok_or("Car no longer owned")?;
        let native = c.wheel();
        let is_gt2 = c.gt2_code().is_some();
        if token == 0 {
            if native.is_some() {
                self.buy_wheel(shop, car, 0).map_err(|e| e.to_string())?;
            } else if c.wheel_design.is_none() {
                return Err("Original wheels already fitted".into());
            }
            self.cars[car].wheel_design = None;
            return Ok(0);
        }
        let e = draw::rims::entry(token).ok_or("Missing wheel")?;
        if !valid(&e.key) {
            return Err("Unsupported wheel code".into());
        }
        if c.wheel_design.as_ref() == Some(&e.key) {
            return Err("Already fitted".into());
        }
        draw::rims::preflight(token).map_err(|_| "Wheel source changed. Reopen the game.")?;
        if is_gt2 && e.kind == "Picture" {
            // Only GT2's own eligible shop rows may change the native setup word.
            let number = draw::wheels::code_of(&e.code).ok_or("Invalid GT2 picture code")?;
            let price = self
                .buy_wheel(shop, car, number)
                .map_err(|e| e.to_string())?;
            self.cars[car].wheel_design = None;
            return Ok(price);
        }
        if native.is_some() {
            self.buy_wheel(shop, car, 0).map_err(|e| e.to_string())?;
        }
        if self.progress.credits < PRICE {
            return Err("Insufficient credits".into());
        }
        self.progress.spend(PRICE).map_err(|e| e.to_string())?;
        self.cars[car].wheel_design = Some(e.key.clone());
        Ok(PRICE)
    }
}

fn commit(dir: &Path, slot: u32, old: &Garage, next: &Garage) -> Result<(), String> {
    if !dir.parent().is_some_and(|p| p.join("WHEEL-LAB").is_file())
        || dir.file_name() != Some(std::ffi::OsStr::new("saves"))
    {
        return Err("Use a dedicated WHEEL-LAB saves folder".into());
    }
    if !engine_storage::writer::flush(Duration::from_secs(3)) {
        return Err("Save busy. Try again.".into());
    }
    let store = Store::new(dir);
    let name = careers::file_name(slot);
    let lock = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.parent().unwrap().join("wheel-order.lock"))
        .map_err(|_| "Cannot lock lab")?;
    lock.try_lock().map_err(|_| "Another order in progress")?;
    match std::fs::read(store.path(&name)) {
        Ok(bytes) => {
            let disk = file::decode(&bytes).map_err(|_| "Save unavailable. Check backup.")?;
            if &disk != old {
                return Err("Career changed. Reload before buying.".into());
            }
        }
        Err(e)
            if e.kind() == std::io::ErrorKind::NotFound
                && old.wheel_profile == [0; 16]
                && !store.path(&format!("{name}.bak")).exists() => {}
        _ => return Err("Save unavailable. Reload before buying.".into()),
    }
    let bytes = file::encode(next);
    if file::decode(&bytes)?.ne(next) {
        return Err("Save round-trip mismatch".into());
    }
    store.write(&name, &bytes).map_err(|e| {
        eprintln!("ORDER storage: {e}");
        "Save failed. Nothing charged.".to_owned()
    })
}

impl crate::Game {
    pub(crate) fn fit_order(&mut self, token: u32, now: f64) -> Result<String, String> {
        let car = self.desk.as_ref().ok_or("Shop closed")?.car();
        let c = self.garage.cars.get(car).ok_or("No car")?;
        if self.garage.current != Some(car)
            || !self.menu.gtauto.order_matches(
                token,
                self.garage.wheel_profile,
                c.wheel_uid,
                c.body.as_ref().unwrap_or(&c.id),
            )
        {
            return Err("Car or preview changed. Try again.".into());
        }
        let mut next = self.garage.clone();
        let price = next.wheel_order(self.shop.as_ref().ok_or("Shop unavailable")?, car, token)?;
        if next.wheel_profile == [0; 16] {
            getrandom::fill(&mut next.wheel_profile)
                .map_err(|_| "Cannot create career identity")?;
        }
        next.assign_wheel_ids();
        if next.cars.iter().any(|c| c.wheel_uid == 0) {
            return Err("Identity space exhausted".into());
        }
        let dir = self.session.store.as_deref().ok_or("Saving unavailable")?;
        let slot = self.session.careers.as_ref().map_or(1, |s| s.running);
        commit(dir, slot, &self.garage, &next)?;
        self.garage = next;
        if let Some(d) = self.desk.as_mut() {
            d.unsaved = None;
        }
        self.garage_changed(false, now);
        if let Some(m) = self.gtauto_model() {
            self.menu.gtauto.set_model(m);
        }
        let c = &self.garage.cars[car];
        eprintln!(
            "ORDER paid={price} balance={} uid={} native={:?} custom={:?}",
            self.garage.progress.credits,
            c.wheel_uid,
            c.wheel(),
            c.wheel_design
        );
        Ok(if price == 0 {
            "Factory wheels restored".into()
        } else {
            format!("Fitted and saved. {price} Cr.")
        })
    }
}
