function varargout = prototype_value(varargin)
% PROTOTYPE_VALUE Call the C prototype_value function.
% Usage: out = ricemath.dimensional.prototype_value(group, model, prototype, unknown)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('prototype_value', varargin{:});
end
