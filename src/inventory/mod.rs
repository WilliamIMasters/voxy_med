pub struct Inventory {
    items: Vec<Option<ItemInstance>>,
    inventory_size: usize,
}

impl Inventory {
    pub fn new(size: usize) -> Self {
        Self {
            inventory_size: size,
            items: (0..size).map(|_x| None).collect(), //Vec::with_capacity(size),
        }
    }

    fn get_empty_slot_index(&self) -> Option<usize> {
        return self.items.iter().position(|n| n.is_none());
    }

    pub fn add_item(&mut self, mut item: ItemInstance) -> bool {
        if item.item_data.is_stackable {
            for slot in self.items.iter_mut() {
                if let Some(existing) = slot {
                    if existing.item_data.uid == item.item_data.uid {
                        let total = (existing.qty as u16) + (item.qty as u16);
                        if total <= (existing.item_data.max_stack as u16) {
                            existing.qty = total as u8;
                            return true;
                        } else {
                            let remaining = total - (existing.item_data.max_stack as u16);
                            existing.qty = existing.item_data.max_stack;
                            item.qty = remaining as u8;
                        }
                    }
                }
            }
        }

        let next_empty_index = self.get_empty_slot_index();
        if next_empty_index.is_some() {
            self.items[next_empty_index.unwrap()] = Some(item);
            return true;
        } else {
            return false;
        }
    }

    pub fn get_item_at(&self, i: usize) -> &Option<ItemInstance> {
        if i > self.inventory_size {
            return &None;
        }
        return &self.items[i];
    }
}

#[derive(Clone)]
pub struct ItemInstance {
    item_data: ItemData,
    qty: u8,
}

#[derive(Clone)]
struct ItemData {
    uid: String,
    name: String,
    is_stackable: bool,
    max_stack: u8,
}

#[cfg(test)]
mod inventory_tests {
    use super::*;

    fn make_item(uid: &str, name: &str, stackable: bool, max_stack: u8, qty: u8) -> ItemInstance {
        ItemInstance {
            item_data: ItemData {
                uid: uid.to_string(),
                name: name.to_string(),
                is_stackable: stackable,
                max_stack,
            },
            qty,
        }
    }

    #[test]
    fn get_empty_slot_index_test() -> Result<(), String> {
        let mut inv = Inventory::new(2);

        let test_item_instance = make_item("apple", "Apple", true, 16, 1);

        let test_item_data2 = ItemData {
            uid: "test-item2".to_string(),
            name: "TestItem2".to_string(),
            is_stackable: true,
            max_stack: 16,
        };
        let test_item_instance2 = ItemInstance { item_data: test_item_data2, qty: 1 };

        assert_eq!(
            0,
            inv.get_empty_slot_index().unwrap(),
            "Inv is empty yet not returning 0 as first empty slot"
        );
        inv.add_item(test_item_instance);
        assert_eq!(
            1,
            inv.get_empty_slot_index().unwrap(),
            "Inv contains 1 item, yet not returninig 1 as empty"
        );
        inv.add_item(test_item_instance2);
        assert_eq!(None, inv.get_empty_slot_index(), "Inv should be full, should return none");

        Ok(())
    }

    /*#[test]
    fn add_item_test() -> Result<(), String> {
        let mut inv = Inventory::new(16);

        let test_item_instance = create_test_item_instace(1);
        inv.add_item(test_item_instance);

        {
            let first_item = inv.get_item_at(0);
            match first_item {
                None => {
                    assert!(false, "No item found");
                }
                Some(item_data) => {
                    assert_eq!(item_data.item_data.name, String::from("TestItem"), "No item found");
                }
            }
        }

        let test_item_instance = create_test_item_instace(1);
        inv.add_item(test_item_instance);

        {
            let first_item = inv.get_item_at(0);
            let second_item = inv.get_item_at(1);
            assert!(second_item.is_none(), "Added the same stackable item, should not have been inserted into a new slot");
            match first_item {
                None => {
                    assert!(false, "No item found");
                }
                Some(item_data) => {
                    assert_eq!(item_data.qty, 2, "added 1 lot of test item twice, qty should be 2");
                }
            }
        }

        Ok(())
    }*/

    #[test]
    fn test_add_item_to_empty_inventory() {
        let mut inv = Inventory::new(3);
        let item = make_item("apple", "Apple", true, 16, 1);

        let result = inv.add_item(item);

        assert!(result);
        assert!(inv.items[0].is_some());
        let stored = inv.items[0].as_ref().unwrap();
        assert_eq!(stored.item_data.name, "Apple");
        assert_eq!(stored.qty, 1);
    }

    #[test]
    fn test_stackable_items_stack_together() {
        let mut inv = Inventory::new(3);
        let item1 = make_item("apple", "Apple", true, 16, 5);
        let item2 = make_item("apple", "Apple", true, 16, 3);

        inv.add_item(item1);
        let result = inv.add_item(item2);

        assert!(result);
        let stored = inv.items[0].as_ref().unwrap();
        assert_eq!(stored.qty, 8);
    }

    #[test]
    fn test_stackable_items_overflow_creates_new_stack() {
        let mut inv = Inventory::new(3);
        let item1 = make_item("apple", "Apple", true, 16, 14);
        let item2 = make_item("apple", "Apple", true, 16, 5);

        inv.add_item(item1);
        let result = inv.add_item(item2);

        assert!(result);
        assert_eq!(inv.items[0].as_ref().unwrap().qty, 16);
        assert_eq!(inv.items[1].as_ref().unwrap().qty, 3); // overflow placed in next slot
    }

    #[test]
    fn test_non_stackable_items_fill_new_slots() {
        let mut inv = Inventory::new(3);
        let sword1 = make_item("sword", "Sword", false, 1, 1);
        let sword2 = make_item("sword", "Sword", false, 1, 1);

        inv.add_item(sword1);
        inv.add_item(sword2);

        assert!(inv.items[0].is_some());
        assert!(inv.items[1].is_some());
        assert_ne!(
            inv.items[0].as_ref().unwrap() as *const _,
            inv.items[1].as_ref().unwrap() as *const _
        );
    }

    #[test]
    fn test_inventory_full_returns_false() {
        let mut inv = Inventory::new(2);
        let sword = make_item("sword", "Sword", false, 1, 1);

        inv.add_item(sword.clone());
        inv.add_item(sword.clone());
        let result = inv.add_item(sword);

        assert!(!result);
        assert!(inv.items.iter().all(|s| s.is_some()));
    }
}
