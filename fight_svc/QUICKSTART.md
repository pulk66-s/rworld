# Fight Service Quick Start - Team-Based Combat

## Setup & Run

1. **Set database URL** (optional):
   ```bash
   export DATABASE_URL="postgres://postgres:password@localhost/helio"
   ```

2. **Run the service**:
   ```bash
   cd fight_svc
   cargo run
   ```

   Listens on `0.0.0.0:3050`

## Quick Test - 2v2 Battle

### 1. Create a 2v2 Fight
```bash
curl -X POST http://localhost:3050/fights \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Epic 2v2 Battle",
    "teams": [
      {
        "team_name": "Team Alpha",
        "players": [
          {"user_id": 1, "card_instance_id": 10, "max_hp": 100},
          {"user_id": 2, "card_instance_id": 11, "max_hp": 100}
        ]
      },
      {
        "team_name": "Team Beta",
        "players": [
          {"user_id": 3, "card_instance_id": 20, "max_hp": 100},
          {"user_id": 4, "card_instance_id": 21, "max_hp": 100}
        ]
      }
    ]
  }'
```

Response shows fight with teams and player IDs.

### 2. Start the Fight
```bash
curl -X POST http://localhost:3050/fights/1/start
```

### 3. Player 1 Attacks Player 3 (cross-team)
```bash
# Get player IDs from the fight state first
curl http://localhost:3050/fights/1

# Then attack (replace target_player_id with actual ID)
curl -X POST http://localhost:3050/fights/1/action \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 1,
    "action_type": "attack",
    "target_player_id": 3
  }'
```

### 4. Next Player's Special Attack
```bash
curl -X POST http://localhost:3050/fights/1/action \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 3,
    "action_type": "special",
    "target_player_id": 1
  }'
```

### 5. Heal Action
```bash
curl -X POST http://localhost:3050/fights/1/action \
  -H "Content-Type: application/json" \
  -d '{
    "user_id": 2,
    "action_type": "heal"
  }'
```

## More Examples

### 3-Way Free-For-All (1v1v1)
```bash
curl -X POST http://localhost:3050/fights \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Triple Threat",
    "teams": [
      {
        "team_name": "Fighter 1",
        "players": [{"user_id": 1, "card_instance_id": 10}]
      },
      {
        "team_name": "Fighter 2",
        "players": [{"user_id": 2, "card_instance_id": 20}]
      },
      {
        "team_name": "Fighter 3",
        "players": [{"user_id": 3, "card_instance_id": 30}]
      }
    ]
  }'
```

### 4v4 Guild War
```bash
curl -X POST http://localhost:3050/fights \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Guild War",
    "teams": [
      {
        "team_name": "Guild Alpha",
        "players": [
          {"user_id": 1, "card_instance_id": 101},
          {"user_id": 2, "card_instance_id": 102},
          {"user_id": 3, "card_instance_id": 103},
          {"user_id": 4, "card_instance_id": 104}
        ]
      },
      {
        "team_name": "Guild Beta",
        "players": [
          {"user_id": 5, "card_instance_id": 201},
          {"user_id": 6, "card_instance_id": 202},
          {"user_id": 7, "card_instance_id": 203},
          {"user_id": 8, "card_instance_id": 204}
        ]
      }
    ]
  }'
```

## Other Operations

### Get Fight State
```bash
curl http://localhost:3050/fights/1
```

### Get Full Battle History
```bash
curl http://localhost:3050/fights/1/details
```

### Forfeit (Entire Team)
```bash
curl -X POST http://localhost:3050/fights/1/forfeit \
  -H "Content-Type: application/json" \
  -d '{"user_id": 1}'
```

### List Active Fights
```bash
curl http://localhost:3050/fights/active?limit=10
```

### Get User's Fight History
```bash
curl http://localhost:3050/users/1/fights?limit=10
```

### Get User's Stats
```bash
curl http://localhost:3050/users/1/stats
```

## Key Points

- **Targeting Required**: Attack and Special actions require `target_player_id`
- **Cross-Team Only**: Can only attack players on different teams
- **Turn Order**: Automatically cycles through all alive players
- **Team Elimination**: When all players in a team are defeated, team is eliminated
- **Winner**: Last team standing wins
- **Forfeit**: Any team member can forfeit for entire team

## Troubleshooting

### "Not your turn"
Check current player with `GET /fights/:id` and look at `current_player_id`.

### "Cannot attack teammates"
Ensure `target_player_id` is on a different team.

### "Target is already defeated"
Choose a target that `is_alive: true`.

### Card Already in Fight
Each card can only be in one active fight at a time.
