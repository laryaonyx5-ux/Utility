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
 * Direct Java integration of the FogRenderer mixin approach used by
 * No Fog Perfected (L3_N0X, MIT), adapted to Utility's single N-key toggle.
 * No second mod or separate fog layer is installed.
 */
@Mixin(value = FogRenderer.class, priority = 900)
public abstract class FogMixin {
    @Shadow
    public abstract FogType getFogType(Camera camera);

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

        FogData fog = cir.getReturnValue();
        if (fog == null) {
            return;
        }

        // Handle every camera fog mode, not only atmospheric Overworld fog.
        FogType fogType = getFogType(camera);
        switch (fogType) {
            case WATER, LAVA, POWDER_SNOW, ATMOSPHERIC -> {
                // Both environmental haze and chunk render-distance fog are disabled.
                fog.environmentalStart = 1.0E9F;
                fog.environmentalEnd = 1.0E9F;
                fog.renderDistanceStart = 1.0E9F;
                fog.renderDistanceEnd = 1.0E9F;
            }
        }
    }
}
