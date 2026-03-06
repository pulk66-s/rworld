# Fight Service - Team-Based Multi-Player Combat

A turn-based combat system supporting **multiple teams with multiple players per team**, enabling strategic team battles in the Helio World game.

## Key Features

✅ **Multi-Team Battles** - Support for 2+ teams fighting simultaneously  
✅ **Multiple Players Per Team** - Each team can have multiple characters  
✅ **Strategic Targeting** - Choose which enemy to attack  
✅ **Team Elimination** - Defeat all players in a team to eliminate them  
✅ **Turn-Based System** - Players alternate turns across all teams  
✅ **Complete Battle History** - Track every action taken  

## Quick Examples

### 2v2 Team Battle
```json
POST /fights
{
  "name": "2v2 Arena",
  "teams": [
    {
      "team_name": "Warriors",
      "players": [
        {"user_id": 1, "card_instance_id": 101},
        {"user_id": 2, "card_instance_id": 102}
      ]
    },
    {
      "team_name": "Mages",
      "players": [
        {"user_id": 3, "card_instance_id": 201},
        {"user_id": 4, "card_instance_id": 202}
      ]
    }
  ]
}
```

### Perform Targeted Attack
```json
POST /fights/1/action
{
  "user_id": 1,
  "action_type": "attack",
  "target_player_id": 42
}
```

## Combat Mechanics

- **Attack**: Base 15 damage, 20% crit, requires target
- **Special**: Base 25 damage, 15% crit, requires target  
- **Heal**: Base 20 HP self-healing
- **Defend**: Defensive stance

All values have ±20% variance. Crits deal 1.5x damage.

## API Endpoints

- `POST /fights` - Create multi-team fight
- `POST /fights/:id/start` - Start the battle
- `POST /fights/:id/action` - Perform action (with targeting)
- `POST /fights/:id/forfeit` - Forfeit entire team
- `GET /fights/:id` - Get fight state
- `GET /fights/:id/details` - Get full battle history
- `GET /fights/active` - List active fights
- `GET /users/:id/fights` - User's fight history
- `GET /users/:id/stats` - User's combat statistics

See [QUICKSTART.md](QUICKSTART.md) for detailed examples.
