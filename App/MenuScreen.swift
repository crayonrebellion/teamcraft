import GameCore
import GameNet
import GameRender
import SwiftUI

struct MenuScreen: View {
    @Bindable var model: AppModel
    @State private var isShared = true
    @State private var isMakingWorld = false
    @State private var joinTarget: JoinTarget?
    @State private var worldForTrash: SavedWorld?
    @State private var showsSettings = false

    enum JoinTarget: Identifiable {
        case game(FoundGame), address
        var id: String { if case .game(let game) = self { "\(game.endpoint)" } else { "address" } }
    }

    var body: some View {
        ZStack {
            LinearGradient(colors: [Color(hex: 0x0D1B26), Color(hex: 0x1D5058), Color(hex: 0xC9793F)],
                           startPoint: .top, endPoint: .bottom).ignoresSafeArea()
            VStack(spacing: 22) {
                VStack(spacing: 4) {
                    Text(gameName).font(.system(size: 60, weight: .heavy)).foregroundStyle(Color.amber)
                    Text("Dig, build, and bring the light back.")
                        .font(.system(.title3)).foregroundStyle(Color.mist)
                }
                profileRow
                HStack(alignment: .top, spacing: 20) {
                    worldList
                    gameList
                }
                .frame(maxWidth: 960, maxHeight: 400)
            }
            .padding(28)
            if showsSettings {
                Color.night.opacity(0.6).ignoresSafeArea()
                SettingsPanel { showsSettings = false }
            }
        }
        .onAppear {
            model.loadWorlds()
            if Demo.playerID == nil { model.findGames() }
        }
        .sheet(isPresented: $isMakingWorld) { NewWorldSheet(model: model, isShared: isShared) }
        .sheet(item: $joinTarget) { JoinSheet(model: model, target: $0) }
        .confirmationDialog("Move \(worldForTrash?.name ?? "") to the Trash?",
                            isPresented: Binding(get: { worldForTrash != nil }, set: { if !$0 { worldForTrash = nil } })) {
            Button("Move to Trash", role: .destructive) { worldForTrash.map(model.moveToTrash) }
        } message: {
            Text("You can put the world back from the Trash.")
        }
    }

    private var profileRow: some View {
        HStack(spacing: 14) {
            TextField("Your name", text: $model.playerName)
                .textFieldStyle(.plain)
                .font(.system(.title3, weight: .semibold))
                .padding(.horizontal, 16).padding(.vertical, 9)
                .background(.black.opacity(0.28), in: .rect(cornerRadius: 3))
                .frame(width: 220)
            HStack(spacing: 7) {
                ForEach(Explorer.colors.indices, id: \.self) { index in
                    Button { model.playerColor = index } label: {
                        Rectangle().fill(Color.explorer(index)).frame(width: 26, height: 26)
                            .overlay(Rectangle().strokeBorder(.white, lineWidth: model.playerColor == index ? 3 : 0))
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel("Scarf color \(index + 1)")
                }
            }
            Button("Settings") { showsSettings = true }.buttonStyle(GameButtonStyle())
        }
        .foregroundStyle(Color.mist)
    }

    private var worldList: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Text("Your worlds").font(.system(.title2, weight: .bold))
                Spacer()
                Toggle("Family can join", isOn: $isShared).toggleStyle(SquareToggleStyle(fillsWidth: false))
            }
            ScrollView {
                VStack(spacing: 8) {
                    if model.worlds.isEmpty { Text("Make your first world.").opacity(0.7).padding(.top, 20) }
                    ForEach(model.worlds) { world in
                        HStack {
                            VStack(alignment: .leading) {
                                Text(world.name).font(.system(.headline))
                                Text("\(world.mode == .survival ? "Survival" : "Creative"), \(world.date, format: .dateTime.day().month().hour().minute())").font(.caption).opacity(0.7)
                            }
                            Spacer()
                            Button("Delete", systemImage: "trash") { worldForTrash = world }
                                .labelStyle(.iconOnly).buttonStyle(.plain).opacity(0.7)
                            Button("Play") { model.play(world, isShared: isShared) }.buttonStyle(GameButtonStyle())
                        }
                        .padding(10)
                        .background(Color.mist.opacity(0.07), in: .rect(cornerRadius: 3))
                    }
                }
            }
            Button("New World") { isMakingWorld = true }.buttonStyle(GameButtonStyle(isMain: true))
        }
        .disabled(model.isBusy)
        .panel()
    }

    private var gameList: some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Family games").font(.system(.title2, weight: .bold))
            ScrollView {
                VStack(spacing: 8) {
                    if model.games.isEmpty {
                        HStack(spacing: 10) {
                            ProgressView().controlSize(.small)
                            Text("The game looks for worlds on your network.").opacity(0.7)
                        }
                        .padding(.top, 20)
                    }
                    ForEach(model.games) { game in
                        HStack {
                            Text(game.name).font(.system(.headline))
                            Spacer()
                            Button("Join") { joinTarget = .game(game) }.buttonStyle(GameButtonStyle())
                        }
                        .padding(10)
                        .background(Color.mist.opacity(0.07), in: .rect(cornerRadius: 3))
                    }
                }
                .frame(maxWidth: .infinity)
            }
            Button("Enter an Address") { joinTarget = .address }.buttonStyle(GameButtonStyle())
        }
        .panel()
    }
}

private struct NewWorldSheet: View {
    let model: AppModel
    let isShared: Bool
    @Environment(\.dismiss) private var dismiss
    @State private var name = ""
    @State private var seed = ""
    @State private var mode = WorldSettings.Mode.survival
    @State private var isPeaceful = false
    @State private var keepsItems = true

    var body: some View {
        Form {
            TextField("Name", text: $name, prompt: Text("New World"))
            TextField("Seed", text: $seed, prompt: Text("Leave empty for a surprise"))
            Picker("Type", selection: $mode) {
                Text("Survival").tag(WorldSettings.Mode.survival)
                Text("Creative").tag(WorldSettings.Mode.creative)
            }
            .pickerStyle(.segmented)
            if mode == .survival {
                Toggle("Peaceful, without creatures of the dark", isOn: $isPeaceful)
                Toggle("Keep items after a rest", isOn: $keepsItems)
            }
        }
        .formStyle(.grouped)
        .navigationTitle("New World")
        .frame(width: 440, height: 300)
        .toolbar {
            ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
            ToolbarItem(placement: .confirmationAction) {
                Button("Create") {
                    dismiss()
                    model.createWorld(name: name, seedText: seed, mode: mode, isPeaceful: isPeaceful, keepsItems: keepsItems,
                                      isShared: isShared)
                }
            }
        }
    }
}

private struct JoinSheet: View {
    let model: AppModel
    let target: MenuScreen.JoinTarget
    @Environment(\.dismiss) private var dismiss
    @State private var address = ""
    @State private var code = ""

    var body: some View {
        Form {
            if case .address = target {
                TextField("Address", text: $address, prompt: Text("192.168.1.20:51234"))
            }
            TextField("Code", text: $code, prompt: Text("The host sees the code after Esc"))
        }
        .formStyle(.grouped)
        .navigationTitle("Join a Game")
        .frame(width: 420, height: 170)
        .toolbar {
            ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
            ToolbarItem(placement: .confirmationAction) {
                Button("Join") {
                    dismiss()
                    let clean = code.trimmingCharacters(in: .whitespaces)
                    if case .game(let game) = target { model.join(game.endpoint, code: clean) }
                    else { model.join(address: address, code: clean) }
                }
                .disabled(code.isEmpty)
            }
        }
    }
}
