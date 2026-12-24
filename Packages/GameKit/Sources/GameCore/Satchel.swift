/// A group of places for items. Players and chests use this type.
public struct Satchel: Sendable, Equatable {
    /// The first places of a player are the bar at the bottom of the screen.
    public static let barCount = 8
    public static let playerCount = 32
    public static let chestCount = 24

    public private(set) var slots: [ItemStack?]

    public init(count: Int = playerCount) { slots = Array(repeating: nil, count: count) }

    public func count(of item: Item) -> Int {
        slots.reduce(0) { $0 + ($1?.item == item ? Int($1!.count) : 0) }
    }

    public func count(of ingredient: Ingredient) -> Int { ingredient.options.reduce(0) { $0 + count(of: $1) } }

    /// Adds items. Returns the items that do not have a place.
    public mutating func add(_ stack: ItemStack) -> ItemStack? {
        var left = stack
        let limit = stack.item.largestCount
        for i in slots.indices where left.count > 0 {
            guard let slot = slots[i], slot.item == left.item, slot.wear == left.wear, slot.count < limit else { continue }
            let moved = min(limit - slot.count, left.count)
            slots[i]!.count += moved
            left.count -= moved
        }
        for i in slots.indices where left.count > 0 && slots[i] == nil {
            let moved = min(limit, left.count)
            slots[i] = ItemStack(left.item, moved, wear: left.wear)
            left.count -= moved
        }
        return left.count > 0 ? left : nil
    }

    /// Removes items from one place. Returns the items, or nil if the place has too few.
    public mutating func take(_ count: UInt16, from slot: Int) -> ItemStack? {
        guard slots.indices.contains(slot), count > 0, var stack = slots[slot], stack.count >= count else { return nil }
        stack.count -= count
        slots[slot] = stack.count > 0 ? stack : nil
        return ItemStack(stack.item, count, wear: stack.wear)
    }

    private mutating func remove(_ ingredient: Ingredient) -> Bool {
        var left = ingredient.count
        for option in ingredient.options {
            for i in slots.indices where left > 0 && slots[i]?.item == option {
                let part = min(slots[i]!.count, left)
                _ = take(part, from: i)
                left -= part
            }
        }
        return left == 0
    }

    public func canMake(_ recipe: Recipe) -> Bool {
        var copy = self
        return copy.make(recipe)
    }

    /// Makes one recipe. The satchel does not change if something is missing or if there is no place.
    public mutating func make(_ recipe: Recipe) -> Bool {
        var copy = self
        for ingredient in recipe.ingredients where !copy.remove(ingredient) { return false }
        guard copy.add(recipe.result) == nil else { return false }
        self = copy
        return true
    }

    /// Moves items from one place to a different place. Different items change places.
    public static func move(from source: inout Satchel, _ from: Int, to target: inout Satchel, _ to: Int, count: UInt16) {
        guard target.slots.indices.contains(to), let old = source.slots.indices.contains(from) ? source.slots[from] : nil,
              count > 0, count <= old.count else { return }
        guard let present = target.slots[to] else {
            target.slots[to] = source.take(count, from: from)
            return
        }
        if present.item == old.item, present.wear == old.wear {
            let moved = min(count, old.item.largestCount - min(present.count, old.item.largestCount))
            guard moved > 0, source.take(moved, from: from) != nil else { return }
            target.slots[to]!.count += moved
        } else if count == old.count {
            source.slots[from] = present
            target.slots[to] = old
        }
    }

    public mutating func move(_ from: Int, to: Int, count: UInt16) {
        guard from != to else { return }
        // Swift does not permit two changes of the same value, so the target is a copy.
        guard slots.indices.contains(from), slots.indices.contains(to) else { return }
        var single = Satchel(count: 1)
        single.slots[0] = slots[from]
        slots[from] = nil
        Satchel.move(from: &single, 0, to: &self, to, count: count)
        slots[from] = single.slots[0]
    }

    /// Uses a tool one time. Returns true when the tool breaks.
    public mutating func useTool(at slot: Int) -> Bool {
        guard slots.indices.contains(slot), let stack = slots[slot], let tool = stack.item.tool else { return false }
        if stack.wear + 1 >= tool.durability {
            slots[slot] = nil
            return true
        }
        slots[slot]!.wear += 1
        return false
    }

    public mutating func removeAll() -> [ItemStack] {
        defer { slots = Array(repeating: nil, count: slots.count) }
        return slots.compactMap { $0 }
    }

    // MARK: Data

    public func write(to writer: inout ByteWriter) {
        writer.write(UInt8(slots.count))
        for slot in slots {
            writer.write(slot?.item.rawValue ?? 0)
            guard let slot else { continue }
            writer.write(slot.count)
            writer.write(slot.wear)
        }
    }

    public init(from reader: inout ByteReader, count: Int) throws {
        guard try reader.read(UInt8.self) == UInt8(count) else { throw DataError.incorrect("satchel size") }
        slots = []
        for _ in 0..<count {
            let number = try reader.read(UInt16.self)
            guard number != 0 else {
                slots.append(nil)
                continue
            }
            let amount = try reader.read(UInt16.self), wear = try reader.read(UInt16.self)
            guard let item = Item(rawValue: number), amount > 0, amount <= item.largestCount,
                  wear < item.tool?.durability ?? 1 else { throw DataError.incorrect("item") }
            slots.append(ItemStack(item, amount, wear: wear))
        }
    }
}
