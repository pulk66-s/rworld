# Card Condition and Burning System

This document explains the card condition system, burning mechanics, and upgrade functionality in the card service.

## Card Conditions

**Note:** Condition is a property of card instances, not cards themselves. Each instance of the same card can have a different condition.

Card instances have conditions that affect their value. Conditions are ordered from worst to best:

1. **Damaged** - Heavily worn card
2. **Played** - Visibly used card  
3. **Lightly Played** - Minor wear
4. **Excellent** - Minimal wear
5. **Near Mint** - Like new
6. **Mint** - Perfect condition

New cards default to **Near Mint** condition.

## Architecture Note

The `CardCondition` enum and related logic (dust values, upgrade costs) are defined in `card_svc`, but condition is stored on `CardInstance` in `card_instance_svc`. This means:
- `Card` represents the card definition (name, rarity, description, etc.)
- `CardInstance` represents a specific owned copy of a card with its own condition
- Multiple instances of the same card can have different conditions

## Burning Cards for Dust

When you burn a card instance, you receive dust based on:
- **Instance Condition**: Higher condition = more dust
- **Card Rarity**: Rarer cards give more dust

### Dust Values by Condition

| Condition | Base Dust |
|-----------|-----------|
| Damaged | 1 |
| Played | 3 |
| Lightly Played | 5 |
| Excellent | 8 |
| Near Mint | 12 |
| Mint | 20 |

### Rarity Multipliers

| Rarity | Multiplier |
|--------|------------|
| Common | 1x |
| Uncommon | 2x |
| Rare | 4x |
| Epic | 8x |
| Legendary | 15x |

### Examples

- **Damaged Common**: 1 × 1 = 1 dust
- **Mint Common**: 20 × 1 = 20 dust
- **Near Mint Rare**: 12 × 4 = 48 dust
- **Mint Legendary**: 20 × 15 = 300 dust

## Upgrading Card Instance Condition

You can spend dust to upgrade a card instance's condition to the next level.

### Upgrade Costs

| From Condition | To Condition | Cost |
|----------------|--------------|------|
| Damaged | Played | 10 dust |
| Played | Lightly Played | 15 dust |
| Lightly Played | Excellent | 25 dust |
| Excellent | Near Mint | 40 dust |
| Near Mint | Mint | 60 dust |
| Mint | - | Cannot upgrade |

## Usage Examples

### Burning a Card Instance

```rust
use card::{BurningService, CardStorage, DustStorage, CardCondition};

let burning_service = BurningService::new(card_storage, dust_storage);

// Get the card instance to burn (from your card_instance storage)
// let card_instance = ...
let condition = card_instance.condition();
let card_id = card_instance.card_id();

// Burn a single card instance
let result = burning_service.burn_card(user_id, card_id, condition).await?;
println!("Burned {} ({}) for {} dust", 
    result.card_name, 
    result.card_condition, 
    result.dust_earned
);

// Preview burn value without actually burning
let dust_value = burning_service.preview_burn(card_id, condition).await?;
println!("This card would give {} dust", dust_value);
```

### Upgrading a Card Instance

```rust
use card::{UpgradeService, CardStorage, DustStorage};
use card_instance::CardInstanceStorage;

let upgrade_service = UpgradeService::new(card_storage, dust_storage);

// Get the card instance to upgrade
let mut card_instance = card_instance_storage.find_one(instance_id).await?;
let current_condition = card_instance.condition();

// Preview upgrade
let preview = upgrade_service.preview_upgrade(
    user_id, 
    card_instance.card_id(), 
    current_condition
).await?;
if let Some(cost) = preview.upgrade_cost {
    println!("Upgrade from {} to {} costs {} dust",
        preview.current_condition,
        preview.next_condition.unwrap(),
        cost
    );
    println!("You have {} dust. Can afford: {}", 
        preview.user_dust, 
        preview.can_afford
    );
}

// Perform upgrade
let result = upgrade_service.upgrade_card(
    user_id, 
    card_instance.card_id(), 
    current_condition
).await?;
println!("Upgraded {} from {} to {} for {} dust",
    result.card_name,
    result.previous_condition,
    result.new_condition,
    result.dust_spent
);

// Update the card instance with the new condition
let new_condition = CardCondition::from_str(&result.new_condition)?;
card_instance.set_condition(new_condition);
card_instance_storage.save_one(card_instance).await?;
```

### Managing Dust

```rust
use card::DustStorage;

let dust_storage = DustStorage::new(db);

// Get user's dust balance
let dust = dust_storage.get_dust(user_id).await?;
println!("User has {} dust", dust);

// Add dust (from burning or other sources)
dust_storage.add_dust(user_id, 50).await?;

// Spend dust (for upgrades or other uses)
dust_storage.subtract_dust(user_id, 25).await?;
```

## Strategic Considerations

### When to Burn vs Upgrade

- **Burn damaged low-rarity cards**: They're worth little, use the dust elsewhere
- **Upgrade rare cards**: Especially if you want to use them or trade them
- **Keep mint legendaries**: Maximum value for trading or showcasing
- **Burn duplicates**: Keep your best condition copy, burn the rest

### Dust Economics

- Burning a **Mint Common** gives 20 dust
- Upgrading **Damaged → Played** costs 10 dust
- Upgrading all the way from **Damaged → Mint** costs: 10 + 15 + 25 + 40 + 60 = **150 dust**
- So it's cheaper to find/keep cards in good condition than to upgrade from damaged!

### Efficiency Tips

1. Burn low-condition common cards for quick dust
2. Focus upgrade spending on rare+ cards
3. Consider the total upgrade cost vs burning value
4. Mint condition is expensive - only upgrade cards you'll keep long-term
