# bezotcorp-calendar

[English](../../README.md) · **Français**

Utilitaires du calendrier grégorien pour les années bissextiles, la durée des mois et l’analyse des dates.

## Installation

```toml
[dependencies]
bezotcorp-calendar = "0.1.0"
```

## Exemple

```rust
use bezotcorp_calendar::Calendar;

assert!(Calendar::is_leap_year(2024));
assert_eq!(Calendar::days_in_month(2024, 2), Some(29));

assert!(Calendar::parse_date("2024-02-29").is_some());
assert!(Calendar::parse_date("2023-02-29").is_none());
```

## Fonctionnalités

- Déterminer si une année grégorienne est bissextile.
- Obtenir le nombre de jours d’un mois.
- Analyser des dates au format `YYYY-MM-DD`.
- Rejeter les dates calendaires invalides.

Une date valide est représentée par un `chrono::NaiveDate`.

## Documentation

- [Documentation](../../documentation/TOC.md)

## Licence

[Apache-2.0](../../LICENSE)
