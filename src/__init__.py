from src import alchemy_database, database_engine

# Initialize engine with a mock schema (use in tests)
engine = database_engine.Engine(schema={
    "amount": {"type": "float"}, 
    "price": {"type": "float"}
})

# Create and insert data
result = result_manager.insert({
    "name": "Banana Pudding",
    "quantity": 5,
    "cost_per_unit": 2.0
}, engine)

print(result.status) # Output: Success
