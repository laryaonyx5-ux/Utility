package fr.utilitymod.mixin;

import fr.utilitymod.UtilityModClient;
import net.minecraft.client.Camera;
import net.minecraft.client.DeltaTracker;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.renderer.fog.FogData;
import net.minecraft.client.renderer.fog.FogRenderer;
import net.minecraft.world.level.material.FogType;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/**
 * Removes Minecraft's environmental and render-distance fog.
 *
 * The FogData handling is adapted from No Fog Perfected by L3_N0X
 * (https://github.com/L3-N0X/no-fog-perfected), licensed under MIT.
 */
@Mixin(value = FogRenderer.class, priority = 900)
public abstract class FogMixin {
    @Shadow
    public abstract FogType getFogType(Camera camera);

    /**
     * In 26.4 setupFog returns the FogData used for the current camera frame.
     * Match No Fog Perfected's approach: move both environmental fog and
     * render-distance fog beyond any practical render distance.
     */
    @Inject(method = "setupFog", at = @At("RETURN"), require = 1)
    private void utilitymod$removeFog(
            Camera camera,
            int renderDistanceInChunks,
            DeltaTracker deltaTracker,
            float darkenWorldAmount,
            ClientLevel level,
            boolean shouldCreateBossFog,
            CallbackInfoReturnable<FogData> cir
    ) {
        if (!UtilityModClient.noFog) {
            return;
        }

        // Resolve the active fog type (atmospheric, water, lava, or powder snow).
        getFogType(camera);

        FogData fog = cir.getReturnValue();
        if (fog == null) {
            return;
        }

        // Keep these values finite, as in No Fog Perfected. Float.MAX_VALUE can
        // produce unstable calculations in downstream rendering code.
        fog.environmentalStart = 1.0E9F;
        fog.environmentalEnd = 1.0E9F;
        fog.renderDistanceStart = 1.0E9F;
        fog.renderDistanceEnd = 1.0E9F;
    }
}
